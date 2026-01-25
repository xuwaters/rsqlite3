use rusqlite::{types::ValueRef, Connection, Result};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;

#[derive(Debug)]
pub enum DbRequest {
    GetTables,
    GetSchema(String),
    ExecuteQuery(String),
}

#[derive(Debug)]
pub enum DbResponse {
    TablesList(Vec<String>),
    QueryResult(QueryParams),
    SchemaResult(SchemaInfo),
    Error(String),
    RowsAffected(usize),
}

#[derive(Debug, Clone)]
pub struct QueryParams {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct TableColumn {
    pub cid: i64,
    pub name: String,
    pub type_: String,
    pub notnull: bool,
    pub dflt_value: Option<String>,
    pub pk: bool,
}

#[derive(Debug, Clone)]
pub struct TableIndex {
    pub seq: i64,
    pub name: String,
    pub unique: bool,
    pub origin: String,
    pub partial: bool,
}

#[derive(Debug, Clone)]
pub struct TableForeignKey {
    pub id: i64,
    pub seq: i64,
    pub table: String,
    pub from: String,
    pub to: String,
    pub on_update: String,
    pub on_delete: String,
    pub match_: String,
}

#[derive(Debug, Clone)]
pub struct SchemaInfo {
    pub columns: Vec<TableColumn>,
    pub indexes: Vec<TableIndex>,
    pub foreign_keys: Vec<TableForeignKey>,
    pub create_sql: String,
}

pub struct Db {
    tx: Sender<DbRequest>,
    #[allow(dead_code)]
    handle: Option<thread::JoinHandle<()>>,
}

impl Db {
    pub fn new(path: PathBuf, tx_response: Sender<DbResponse>) -> Self {
        let (tx_request, rx_request) = std::sync::mpsc::channel();

        let handle = thread::spawn(move || {
            let conn_result = Connection::open(&path);
            match conn_result {
                Ok(conn) => loop {
                    match rx_request.recv() {
                        Ok(request) => match request {
                            DbRequest::GetTables => {
                                let res = get_tables(&conn);
                                match res {
                                    Ok(tables) => {
                                        let _ = tx_response.send(DbResponse::TablesList(tables));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::GetSchema(table) => {
                                let res = get_schema(&conn, &table);
                                match res {
                                    Ok(info) => {
                                        let _ = tx_response.send(DbResponse::SchemaResult(info));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::ExecuteQuery(sql) => {
                                let res = execute_query(&conn, &sql);
                                match res {
                                    Ok(response) => {
                                        let _ = tx_response.send(response);
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                        },
                        Err(_) => break, // Channel closed, exit thread
                    }
                },
                Err(e) => {
                    let _ =
                        tx_response.send(DbResponse::Error(format!("Failed to open DB: {}", e)));
                }
            }
        });

        Self {
            tx: tx_request,
            handle: Some(handle),
        }
    }

    pub fn send(&self, req: DbRequest) {
        let _ = self.tx.send(req);
    }
}

fn get_tables(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt =
        conn.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    let mut tables = Vec::new();
    for table in rows {
        tables.push(table?);
    }
    Ok(tables)
}

fn execute_query(conn: &Connection, sql: &str) -> Result<DbResponse> {
    // Basic check to see if it's a SELECT (or similar) or a modification
    let mut stmt = conn.prepare(sql)?;
    if stmt.column_count() > 0 {
        // It's a query that returns data
        let columns: Vec<String> = stmt
            .column_names()
            .into_iter()
            .map(|s| s.to_string())
            .collect();
        let col_count = columns.len();

        // We need to map values to string for display
        let mut rows_iter = stmt.query([])?;
        let mut result_rows = Vec::new();

        while let Some(row) = rows_iter.next()? {
            let mut row_data = Vec::with_capacity(col_count);
            for idx in 0..col_count {
                let val_ref = row.get_ref(idx)?;
                let val_str = match val_ref {
                    ValueRef::Null => "NULL".to_string(),
                    ValueRef::Integer(i) => i.to_string(),
                    ValueRef::Real(f) => f.to_string(),
                    ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
                    ValueRef::Blob(_) => "<BLOB>".to_string(),
                };
                row_data.push(val_str);
            }
            result_rows.push(row_data);
        }

        Ok(DbResponse::QueryResult(QueryParams {
            columns,
            rows: result_rows,
        }))
    } else {
        // It's a modification (UPDATE, DELETE, INSERT, etc.)
        drop(stmt);
        let affected = conn.execute(sql, [])?;
        Ok(DbResponse::RowsAffected(affected))
    }
}

fn get_schema(conn: &Connection, table: &str) -> Result<SchemaInfo> {
    // 1. Get Columns
    let mut stmt = conn.prepare(&format!("PRAGMA table_info('{}')", table))?;
    let rows = stmt.query_map([], |row| {
        Ok(TableColumn {
            cid: row.get(0)?,
            name: row.get(1)?,
            type_: row.get(2)?,
            notnull: row.get::<_, i64>(3)? != 0,
            dflt_value: row.get(4)?,
            pk: row.get::<_, i64>(5)? != 0,
        })
    })?;
    let mut columns = Vec::new();
    for col in rows {
        columns.push(col?);
    }

    // 2. Get Indexes
    let mut stmt = conn.prepare(&format!("PRAGMA index_list('{}')", table))?;
    let rows = stmt.query_map([], |row| {
        Ok(TableIndex {
            seq: row.get(0)?,
            name: row.get(1)?,
            unique: row.get::<_, i64>(2)? != 0,
            origin: row.get(3)?,
            partial: row.get::<_, i64>(4)? != 0,
        })
    })?;
    let mut indexes = Vec::new();
    for idx in rows {
        indexes.push(idx?);
    }

    // 3. Get Foreign Keys
    let mut stmt = conn.prepare(&format!("PRAGMA foreign_key_list('{}')", table))?;
    let rows = stmt.query_map([], |row| {
        Ok(TableForeignKey {
            id: row.get(0)?,
            seq: row.get(1)?,
            table: row.get(2)?,
            from: row.get(3)?,
            to: row.get(4)?,
            on_update: row.get(5)?,
            on_delete: row.get(6)?,
            match_: row.get(7)?,
        })
    })?;
    let mut foreign_keys = Vec::new();
    for fk in rows {
        foreign_keys.push(fk?);
    }

    // 4. Get Create SQL
    let mut stmt = conn.prepare("SELECT sql FROM sqlite_master WHERE type='table' AND name=?1")?;
    let mut rows = stmt.query(rusqlite::params![table])?;
    let create_sql = if let Some(row) = rows.next()? {
        row.get::<_, String>(0)?
    } else {
        String::new()
    };

    Ok(SchemaInfo {
        columns,
        indexes,
        foreign_keys,
        create_sql,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn test_db_ops() {
        let path = PathBuf::from(":memory:");
        let (tx, rx) = mpsc::channel();
        let _db = Db::new(path, tx);

        // 1. Create table
        _db.send(DbRequest::ExecuteQuery(
            "CREATE TABLE test (id INTEGER PRIMARY KEY, val TEXT)".to_string(),
        ));
        // Helper to receive response
        fn recv(rx: &mpsc::Receiver<DbResponse>) -> DbResponse {
            rx.recv_timeout(Duration::from_secs(1))
                .expect("Timed out waiting for DB")
        }

        match recv(&rx) {
            DbResponse::RowsAffected(_) => {}
            r => panic!("Expected RowsAffected, got {:?}", r),
        }

        // 2. Insert
        _db.send(DbRequest::ExecuteQuery(
            "INSERT INTO test (val) VALUES ('hello')".to_string(),
        ));
        match recv(&rx) {
            DbResponse::RowsAffected(1) => {}
            r => panic!("Expected RowsAffected(1), got {:?}", r),
        }

        // 3. Select
        _db.send(DbRequest::ExecuteQuery("SELECT * FROM test".to_string()));
        match recv(&rx) {
            DbResponse::QueryResult(res) => {
                assert_eq!(res.columns, vec!["id", "val"]);
                assert_eq!(res.rows.len(), 1);
                assert_eq!(res.rows[0][1], "hello");
            }
            r => panic!("Expected QueryResult, got {:?}", r),
        }

        // 4. Get Tables
        _db.send(DbRequest::GetTables);
        match recv(&rx) {
            DbResponse::TablesList(tables) => {
                assert!(tables.contains(&"test".to_string()));
            }
            r => panic!("Expected TablesList, got {:?}", r),
        }
    }
}

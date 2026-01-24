use rusqlite::{types::ValueRef, Connection, Result};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;

#[derive(Debug)]
pub enum DbRequest {
    GetTables,
    ExecuteQuery(String),
}

#[derive(Debug)]
pub enum DbResponse {
    TablesList(Vec<String>),
    QueryResult(QueryParams),
    Error(String),
    RowsAffected(usize),
}

#[derive(Debug, Clone)]
pub struct QueryParams {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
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
    // This is naive; rusqlite's execute vs prepare depends on intent.
    // We can try prepare first; if it has columns, it's a query.
    // If it fails or returns strict 0 cols, maybe use execute.
    // Actually, `stmt.column_count()` is reliable.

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
        // drop stmt to avoid borrow issues if we need to re-prepare (though we don't here)
        drop(stmt);
        let affected = conn.execute(sql, [])?;
        Ok(DbResponse::RowsAffected(affected))
    }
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

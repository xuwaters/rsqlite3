use rusqlite::{types::ValueRef, Connection, Result};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;
use std::collections::HashMap;
use crate::table_manager::{TableBuilder, IndexDefinition};

#[derive(Debug, Clone, PartialEq)]
pub enum SqliteType {
    Integer,
    Text,
    Real,
    Blob,
    Null,
}

#[derive(Debug, Clone)]
pub struct CellValue {
    pub value: String,
    pub data_type: SqliteType,
    pub is_null: bool,
    pub is_modified: bool,
}

#[derive(Debug, Clone)]
pub struct ColumnMeta {
    pub name: String,
    pub data_type: SqliteType,
    pub is_pk: bool,
    pub is_nullable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RowState {
    Unchanged,
    Modified,
    Inserted,
    Deleted,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub cells: Vec<CellValue>,
    pub row_state: RowState,
    pub original_pk_values: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct EditableQueryResult {
    pub table_name: Option<String>,
    pub columns: Vec<ColumnMeta>,
    pub rows: Vec<Row>,
    pub primary_key_columns: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct RowChange {
    pub row_state: RowState,
    pub pk_values: Vec<String>,
    pub values: HashMap<String, String>,
}

#[derive(Debug)]
pub enum DbRequest {
    GetTables,
    GetSchema(String),
    ExecuteQuery(String),
    GetEditableData(String),  // table_name
    UpdateRow {
        table: String,
        pk_columns: Vec<String>,
        pk_values: Vec<String>,
        updates: HashMap<String, String>,
    },
    InsertRow {
        table: String,
        values: HashMap<String, String>,
    },
    DeleteRow {
        table: String,
        pk_columns: Vec<String>,
        pk_values: Vec<String>,
    },
    CommitChanges {
        table: String,
        changes: Vec<RowChange>,
    },
    BeginTransaction,
    CommitTransaction,
    RollbackTransaction,
    CreateTable(TableBuilder),
    DropTable(String),
    CreateIndex { table: String, index: IndexDefinition },
    DropIndex(String),
    ExportCsv { sql: String, path: String },
    ExportJson { sql: String, path: String },
    ExportSqlDump { tables: Option<Vec<String>>, path: String, include_data: bool },
}

#[derive(Debug)]
pub enum DbResponse {
    TablesList(Vec<String>),
    QueryResult(QueryParams),
    SchemaResult(SchemaInfo),
    Error(String),
    RowsAffected(usize),
    EditableData(EditableQueryResult),
    OperationSuccess(String),
    TransactionBegun,
    TransactionCommitted,
    TransactionRolledBack,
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
                            DbRequest::GetEditableData(table) => {
                                let res = get_editable_data(&conn, &table);
                                match res {
                                    Ok(data) => {
                                        let _ = tx_response.send(DbResponse::EditableData(data));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::UpdateRow { table, pk_columns, pk_values, updates } => {
                                let res = update_row(&conn, &table, &pk_columns, &pk_values, &updates);
                                match res {
                                    Ok(msg) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(msg));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::InsertRow { table, values } => {
                                let res = insert_row(&conn, &table, &values);
                                match res {
                                    Ok(msg) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(msg));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::DeleteRow { table, pk_columns, pk_values } => {
                                let res = delete_row(&conn, &table, &pk_columns, &pk_values);
                                match res {
                                    Ok(msg) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(msg));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::CommitChanges { table, changes } => {
                                let res = commit_changes(&conn, &table, &changes);
                                match res {
                                    Ok(n) => {
                                        let _ = tx_response.send(DbResponse::RowsAffected(n));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::BeginTransaction => {
                                match conn.execute("BEGIN TRANSACTION", []) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::TransactionBegun);
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::CommitTransaction => {
                                match conn.execute("COMMIT", []) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::TransactionCommitted);
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::RollbackTransaction => {
                                match conn.execute("ROLLBACK", []) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::TransactionRolledBack);
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::CreateTable(builder) => {
                                match crate::table_manager::create_table(&conn, &builder) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(
                                            format!("Created table '{}'", builder.name)
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::DropTable(table_name) => {
                                match crate::table_manager::drop_table(&conn, &table_name) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(
                                            format!("Dropped table '{}'", table_name)
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::CreateIndex { table, index } => {
                                match crate::table_manager::create_index(&conn, &table, &index) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(
                                            format!("Created index '{}'", index.name)
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::DropIndex(index_name) => {
                                match crate::table_manager::drop_index(&conn, &index_name) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(
                                            format!("Dropped index '{}'", index_name)
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::ExportCsv { sql, path } => {
                                match crate::import_export::export_to_csv(&conn, &sql, std::path::Path::new(&path)) {
                                    Ok(count) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(
                                            format!("Exported {} rows to {}", count, path)
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::ExportJson { sql, path } => {
                                match crate::import_export::export_to_json(&conn, &sql, std::path::Path::new(&path)) {
                                    Ok(count) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(
                                            format!("Exported {} rows to {}", count, path)
                                        ));
                                    }
                                    Err(e) => {
                                        let _ = tx_response.send(DbResponse::Error(e.to_string()));
                                    }
                                }
                            }
                            DbRequest::ExportSqlDump { tables, path, include_data } => {
                                let tables_ref = tables.as_ref().map(|t| t.as_slice());
                                match crate::import_export::export_sql_dump(&conn, tables_ref, std::path::Path::new(&path), include_data) {
                                    Ok(_) => {
                                        let _ = tx_response.send(DbResponse::OperationSuccess(
                                            format!("Exported SQL dump to {}", path)
                                        ));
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

fn infer_sqlite_type(value_ref: ValueRef) -> SqliteType {
    match value_ref {
        ValueRef::Null => SqliteType::Null,
        ValueRef::Integer(_) => SqliteType::Integer,
        ValueRef::Real(_) => SqliteType::Real,
        ValueRef::Text(_) => SqliteType::Text,
        ValueRef::Blob(_) => SqliteType::Blob,
    }
}

fn get_editable_data(conn: &Connection, table: &str) -> Result<EditableQueryResult> {
    // Get table schema to identify primary keys
    let schema = get_schema(conn, table)?;
    let pk_columns: Vec<usize> = schema
        .columns
        .iter()
        .enumerate()
        .filter_map(|(i, col)| if col.pk { Some(i) } else { None })
        .collect();

    let _pk_names: Vec<String> = schema
        .columns
        .iter()
        .filter(|col| col.pk)
        .map(|col| col.name.clone())
        .collect();

    // Build column metadata
    let column_meta: Vec<ColumnMeta> = schema
        .columns
        .iter()
        .map(|col| {
            let data_type = match col.type_.to_uppercase().as_str() {
                t if t.contains("INT") => SqliteType::Integer,
                t if t.contains("TEXT") || t.contains("CHAR") || t.contains("CLOB") => SqliteType::Text,
                t if t.contains("REAL") || t.contains("FLOA") || t.contains("DOUB") => SqliteType::Real,
                t if t.contains("BLOB") => SqliteType::Blob,
                _ => SqliteType::Text, // Default to text
            };
            ColumnMeta {
                name: col.name.clone(),
                data_type,
                is_pk: col.pk,
                is_nullable: !col.notnull,
            }
        })
        .collect();

    // Fetch all rows from table
    let sql = format!("SELECT * FROM {}", table);
    let mut stmt = conn.prepare(&sql)?;
    let col_count = stmt.column_count();

    let mut rows_iter = stmt.query([])?;
    let mut result_rows = Vec::new();

    while let Some(row) = rows_iter.next()? {
        let mut cells = Vec::with_capacity(col_count);
        let mut pk_values = Vec::new();

        for idx in 0..col_count {
            let val_ref = row.get_ref(idx)?;
            let is_null = matches!(val_ref, ValueRef::Null);
            let data_type = infer_sqlite_type(val_ref);

            let val_str = match val_ref {
                ValueRef::Null => "NULL".to_string(),
                ValueRef::Integer(i) => i.to_string(),
                ValueRef::Real(f) => f.to_string(),
                ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
                ValueRef::Blob(_) => "<BLOB>".to_string(),
            };

            // Store PK values for WHERE clause
            if pk_columns.contains(&idx) {
                pk_values.push(val_str.clone());
            }

            cells.push(CellValue {
                value: val_str,
                data_type,
                is_null,
                is_modified: false,
            });
        }

        result_rows.push(Row {
            cells,
            row_state: RowState::Unchanged,
            original_pk_values: pk_values,
        });
    }

    Ok(EditableQueryResult {
        table_name: Some(table.to_string()),
        columns: column_meta,
        rows: result_rows,
        primary_key_columns: pk_columns,
    })
}

fn update_row(
    conn: &Connection,
    table: &str,
    pk_columns: &[String],
    pk_values: &[String],
    updates: &HashMap<String, String>,
) -> Result<String> {
    if pk_columns.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }

    let set_clause: Vec<String> = updates
        .iter()
        .map(|(col, val)| {
            if val == "NULL" {
                format!("{} = NULL", col)
            } else {
                format!("{} = ?", col)
            }
        })
        .collect();

    let where_clause: Vec<String> = pk_columns
        .iter()
        .map(|col| format!("{} = ?", col))
        .collect();

    let sql = format!(
        "UPDATE {} SET {} WHERE {}",
        table,
        set_clause.join(", "),
        where_clause.join(" AND ")
    );

    // Build params: first SET values, then WHERE values
    let mut params: Vec<&str> = Vec::new();
    for (_, val) in updates.iter() {
        if val != "NULL" {
            params.push(val.as_str());
        }
    }
    for pk_val in pk_values.iter() {
        params.push(pk_val.as_str());
    }

    conn.execute(&sql, rusqlite::params_from_iter(params))?;
    Ok(format!("Updated 1 row in {}", table))
}

fn insert_row(conn: &Connection, table: &str, values: &HashMap<String, String>) -> Result<String> {
    let columns: Vec<&String> = values.keys().collect();
    let placeholders: Vec<&str> = values
        .values()
        .map(|v| if v == "NULL" { "NULL" } else { "?" })
        .collect();

    let sql = format!(
        "INSERT INTO {} ({}) VALUES ({})",
        table,
        columns.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
        placeholders.join(", ")
    );

    let params: Vec<&str> = values
        .values()
        .filter(|v| *v != "NULL")
        .map(|s| s.as_str())
        .collect();

    conn.execute(&sql, rusqlite::params_from_iter(params))?;
    Ok(format!("Inserted 1 row into {}", table))
}

fn delete_row(
    conn: &Connection,
    table: &str,
    pk_columns: &[String],
    pk_values: &[String],
) -> Result<String> {
    if pk_columns.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }

    let where_clause: Vec<String> = pk_columns
        .iter()
        .map(|col| format!("{} = ?", col))
        .collect();

    let sql = format!(
        "DELETE FROM {} WHERE {}",
        table,
        where_clause.join(" AND ")
    );

    let params: Vec<&str> = pk_values.iter().map(|s| s.as_str()).collect();
    conn.execute(&sql, rusqlite::params_from_iter(params))?;
    Ok(format!("Deleted 1 row from {}", table))
}

fn commit_changes(conn: &Connection, table: &str, changes: &[RowChange]) -> Result<usize> {
    let schema = get_schema(conn, table)?;
    let pk_columns: Vec<String> = schema
        .columns
        .iter()
        .filter(|col| col.pk)
        .map(|col| col.name.clone())
        .collect();

    conn.execute("BEGIN TRANSACTION", [])?;

    let mut affected = 0;

    for change in changes {
        match change.row_state {
            RowState::Modified => {
                update_row(conn, table, &pk_columns, &change.pk_values, &change.values)?;
                affected += 1;
            }
            RowState::Inserted => {
                insert_row(conn, table, &change.values)?;
                affected += 1;
            }
            RowState::Deleted => {
                delete_row(conn, table, &pk_columns, &change.pk_values)?;
                affected += 1;
            }
            RowState::Unchanged => {}
        }
    }

    conn.execute("COMMIT", [])?;
    Ok(affected)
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

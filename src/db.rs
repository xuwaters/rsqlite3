use rusqlite::{types::ValueRef, Connection, Result};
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

#[derive(Debug, Clone)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub rows_affected: Option<usize>,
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

/// Get list of all tables in the database
pub fn get_tables(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt =
        conn.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    let mut tables = Vec::new();
    for table in rows {
        tables.push(table?);
    }
    Ok(tables)
}

/// Execute a SQL query or command
pub fn execute_query(conn: &Connection, sql: &str) -> Result<QueryResult> {
    // Trim the SQL to check if it's actually empty
    let trimmed_sql = sql.trim();
    if trimmed_sql.is_empty() {
        return Ok(QueryResult {
            columns: vec![],
            rows: vec![],
            rows_affected: None,
        });
    }

    let mut stmt = conn.prepare(sql)?;

    if stmt.column_count() > 0 {
        // It's a query that returns data
        let columns: Vec<String> = stmt
            .column_names()
            .into_iter()
            .map(|s| s.to_string())
            .collect();
        let col_count = columns.len();

        let mut rows_iter = stmt.query([])?;
        let mut result_rows = Vec::new();

        while let Some(row) = rows_iter.next()? {
            let mut row_data = Vec::with_capacity(col_count);
            for idx in 0..col_count {
                let val_ref = row.get_ref(idx)?;
                let val_str = value_to_string(val_ref);
                row_data.push(val_str);
            }
            result_rows.push(row_data);
        }

        Ok(QueryResult {
            columns,
            rows: result_rows,
            rows_affected: None,
        })
    } else {
        // It's a modification (UPDATE, DELETE, INSERT, etc.)
        drop(stmt);
        let affected = conn.execute(sql, [])?;
        Ok(QueryResult {
            columns: vec![],
            rows: vec![],
            rows_affected: Some(affected),
        })
    }
}

/// Convert a SQLite value reference to a string for display
pub fn value_to_string(val_ref: ValueRef) -> String {
    match val_ref {
        ValueRef::Null => "NULL".to_string(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(f) => f.to_string(),
        ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
        ValueRef::Blob(_) => "<BLOB>".to_string(),
    }
}

/// Get schema information for a table
pub fn get_schema(conn: &Connection, table: &str) -> Result<SchemaInfo> {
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

/// Get editable data from a table (used by TUI, may be removed later)
pub fn get_editable_data(conn: &Connection, table: &str) -> Result<EditableQueryResult> {
    let schema = get_schema(conn, table)?;
    let pk_columns: Vec<usize> = schema
        .columns
        .iter()
        .enumerate()
        .filter_map(|(i, col)| if col.pk { Some(i) } else { None })
        .collect();

    let column_meta: Vec<ColumnMeta> = schema
        .columns
        .iter()
        .map(|col| {
            let data_type = match col.type_.to_uppercase().as_str() {
                t if t.contains("INT") => SqliteType::Integer,
                t if t.contains("TEXT") || t.contains("CHAR") || t.contains("CLOB") => SqliteType::Text,
                t if t.contains("REAL") || t.contains("FLOA") || t.contains("DOUB") => SqliteType::Real,
                t if t.contains("BLOB") => SqliteType::Blob,
                _ => SqliteType::Text,
            };
            ColumnMeta {
                name: col.name.clone(),
                data_type,
                is_pk: col.pk,
                is_nullable: !col.notnull,
            }
        })
        .collect();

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
            let val_str = value_to_string(val_ref);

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

/// Update a row in a table
pub fn update_row(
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

/// Insert a row into a table
pub fn insert_row(conn: &Connection, table: &str, values: &HashMap<String, String>) -> Result<String> {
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

/// Delete a row from a table
pub fn delete_row(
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

/// Commit multiple row changes in a transaction
pub fn commit_changes(conn: &Connection, table: &str, changes: &[RowChange]) -> Result<usize> {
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

/// Create a table
pub fn create_table(conn: &Connection, builder: &TableBuilder) -> Result<()> {
    crate::table_manager::create_table(conn, builder)
}

/// Drop a table
pub fn drop_table(conn: &Connection, table_name: &str) -> Result<()> {
    crate::table_manager::drop_table(conn, table_name)
}

/// Create an index
pub fn create_index(conn: &Connection, table: &str, index: &IndexDefinition) -> Result<()> {
    crate::table_manager::create_index(conn, table, index)
}

/// Drop an index
pub fn drop_index(conn: &Connection, index_name: &str) -> Result<()> {
    crate::table_manager::drop_index(conn, index_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_ops() {
        let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

        // 1. Create table
        let result = execute_query(&conn, "CREATE TABLE test (id INTEGER PRIMARY KEY, val TEXT)");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().rows_affected, Some(0));

        // 2. Insert
        let result = execute_query(&conn, "INSERT INTO test (val) VALUES ('hello')");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().rows_affected, Some(1));

        // 3. Select
        let result = execute_query(&conn, "SELECT * FROM test").unwrap();
        assert_eq!(result.columns, vec!["id", "val"]);
        assert_eq!(result.rows.len(), 1);
        assert_eq!(result.rows[0][1], "hello");

        // 4. Get Tables
        let tables = get_tables(&conn).unwrap();
        assert!(tables.contains(&"test".to_string()));
    }
}

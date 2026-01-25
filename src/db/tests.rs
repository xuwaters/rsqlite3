use super::*;

#[test]
fn test_db_ops() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    // 1. Create table
    let result = execute_query(
        &conn,
        "CREATE TABLE test (id INTEGER PRIMARY KEY, val TEXT)",
    );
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

// ===================
// execute_query edge cases
// ===================

#[test]
fn test_execute_query_empty_sql() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    let result = execute_query(&conn, "").unwrap();
    assert!(result.columns.is_empty());
    assert!(result.rows.is_empty());
    assert!(result.rows_affected.is_none());
}

#[test]
fn test_execute_query_whitespace_sql() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    let result = execute_query(&conn, "   \n\t  ").unwrap();
    assert!(result.columns.is_empty());
    assert!(result.rows.is_empty());
}

#[test]
fn test_execute_query_null_values() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (id INTEGER, val TEXT)").unwrap();
    execute_query(&conn, "INSERT INTO test (id, val) VALUES (1, NULL)").unwrap();

    let result = execute_query(&conn, "SELECT * FROM test").unwrap();
    assert_eq!(result.rows[0][1], "NULL");
}

#[test]
fn test_execute_query_integer_values() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE nums (val INTEGER)").unwrap();
    execute_query(&conn, "INSERT INTO nums VALUES (42), (-100), (0)").unwrap();

    let result = execute_query(&conn, "SELECT * FROM nums ORDER BY val").unwrap();
    assert_eq!(result.rows[0][0], "-100");
    assert_eq!(result.rows[1][0], "0");
    assert_eq!(result.rows[2][0], "42");
}

#[test]
fn test_execute_query_real_values() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE reals (val REAL)").unwrap();
    execute_query(&conn, "INSERT INTO reals VALUES (3.14), (-2.5)").unwrap();

    let result = execute_query(&conn, "SELECT * FROM reals ORDER BY val").unwrap();
    assert_eq!(result.rows[0][0], "-2.5");
    assert_eq!(result.rows[1][0], "3.14");
}

#[test]
fn test_execute_query_blob_values() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE blobs (data BLOB)").unwrap();
    let blob_data: &[u8] = &[0x01, 0x02, 0x03];
    conn.execute("INSERT INTO blobs VALUES (?)", [blob_data])
        .unwrap();

    let result = execute_query(&conn, "SELECT * FROM blobs").unwrap();
    assert_eq!(result.rows[0][0], "<BLOB>");
}

#[test]
fn test_execute_query_special_characters() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (val TEXT)").unwrap();
    execute_query(&conn, "INSERT INTO test VALUES ('hello''world')").unwrap();
    execute_query(&conn, "INSERT INTO test VALUES ('line1\nline2')").unwrap();

    let result = execute_query(&conn, "SELECT * FROM test").unwrap();
    assert_eq!(result.rows[0][0], "hello'world");
    assert_eq!(result.rows[1][0], "line1\nline2");
}

#[test]
fn test_execute_query_multiple_inserts() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (id INTEGER)").unwrap();
    let result = execute_query(&conn, "INSERT INTO test VALUES (1), (2), (3)").unwrap();

    assert_eq!(result.rows_affected, Some(3));
}

#[test]
fn test_execute_query_update() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (id INTEGER, val TEXT)").unwrap();
    execute_query(&conn, "INSERT INTO test VALUES (1, 'a'), (2, 'b')").unwrap();

    let result = execute_query(&conn, "UPDATE test SET val = 'updated'").unwrap();
    assert_eq!(result.rows_affected, Some(2));
}

#[test]
fn test_execute_query_delete() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (id INTEGER)").unwrap();
    execute_query(&conn, "INSERT INTO test VALUES (1), (2), (3)").unwrap();

    let result = execute_query(&conn, "DELETE FROM test WHERE id > 1").unwrap();
    assert_eq!(result.rows_affected, Some(2));
}

#[test]
fn test_execute_query_no_rows() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (id INTEGER)").unwrap();

    let result = execute_query(&conn, "SELECT * FROM test").unwrap();
    assert_eq!(result.columns, vec!["id"]);
    assert!(result.rows.is_empty());
}

// ===================
// get_tables tests
// ===================

#[test]
fn test_get_tables_empty() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    let tables = get_tables(&conn).unwrap();
    assert!(tables.is_empty());
}

#[test]
fn test_get_tables_multiple() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE alpha (id INTEGER)").unwrap();
    execute_query(&conn, "CREATE TABLE beta (id INTEGER)").unwrap();
    execute_query(&conn, "CREATE TABLE gamma (id INTEGER)").unwrap();

    let tables = get_tables(&conn).unwrap();
    assert_eq!(tables.len(), 3);
    // Tables should be sorted alphabetically
    assert_eq!(tables[0], "alpha");
    assert_eq!(tables[1], "beta");
    assert_eq!(tables[2], "gamma");
}

#[test]
fn test_get_tables_excludes_sqlite_internal() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (id INTEGER)").unwrap();

    let tables = get_tables(&conn).unwrap();
    // Should not include sqlite_sequence or other internal tables
    assert!(!tables.iter().any(|t| t.starts_with("sqlite_")));
}

// ===================
// get_schema tests
// ===================

#[test]
fn test_get_schema_basic() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(
        &conn,
        "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT)",
    )
    .unwrap();

    let schema = get_schema(&conn, "users").unwrap();

    assert_eq!(schema.columns.len(), 3);

    // Check column properties
    let id_col = &schema.columns[0];
    assert_eq!(id_col.name, "id");
    assert!(id_col.pk);

    let name_col = &schema.columns[1];
    assert_eq!(name_col.name, "name");
    assert!(name_col.notnull);

    let email_col = &schema.columns[2];
    assert_eq!(email_col.name, "email");
    assert!(!email_col.notnull);
}

#[test]
fn test_get_schema_with_default() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(
        &conn,
        "CREATE TABLE test (id INTEGER, status TEXT DEFAULT 'pending')",
    )
    .unwrap();

    let schema = get_schema(&conn, "test").unwrap();

    let status_col = &schema.columns[1];
    assert_eq!(status_col.dflt_value, Some("'pending'".to_string()));
}

#[test]
fn test_get_schema_create_sql() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    execute_query(&conn, "CREATE TABLE test (id INTEGER PRIMARY KEY)").unwrap();

    let schema = get_schema(&conn, "test").unwrap();

    assert!(schema.create_sql.contains("CREATE TABLE"));
    assert!(schema.create_sql.contains("test"));
}

#[test]
fn test_get_schema_nonexistent_table() {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");

    let schema = get_schema(&conn, "nonexistent").unwrap();

    // Should return empty schema for non-existent table
    assert!(schema.columns.is_empty());
    assert!(schema.create_sql.is_empty());
}

// ===================
// value_to_string tests
// ===================

#[test]
fn test_value_to_string_null() {
    let result = value_to_string(ValueRef::Null);
    assert_eq!(result, "NULL");
}

#[test]
fn test_value_to_string_integer() {
    let result = value_to_string(ValueRef::Integer(42));
    assert_eq!(result, "42");

    let result = value_to_string(ValueRef::Integer(-100));
    assert_eq!(result, "-100");

    let result = value_to_string(ValueRef::Integer(0));
    assert_eq!(result, "0");
}

#[allow(clippy::approx_constant)]
#[test]
fn test_value_to_string_real() {
    let result = value_to_string(ValueRef::Real(3.14));
    assert_eq!(result, "3.14");

    let result = value_to_string(ValueRef::Real(-2.5));
    assert_eq!(result, "-2.5");
}

#[test]
fn test_value_to_string_text() {
    let result = value_to_string(ValueRef::Text(b"hello"));
    assert_eq!(result, "hello");

    let result = value_to_string(ValueRef::Text(b""));
    assert_eq!(result, "");
}

#[test]
fn test_value_to_string_blob() {
    let result = value_to_string(ValueRef::Blob(&[1, 2, 3]));
    assert_eq!(result, "<BLOB>");
}

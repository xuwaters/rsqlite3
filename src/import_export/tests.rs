use std::fs;

use rusqlite::Connection;

use super::*;

#[test]
fn test_csv_export() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE test (id INTEGER, name TEXT)", [])
        .unwrap();
    conn.execute("INSERT INTO test VALUES (1, 'Alice')", [])
        .unwrap();
    conn.execute("INSERT INTO test VALUES (2, 'Bob')", [])
        .unwrap();

    let path = Path::new("/tmp/test_export.csv");
    let count = export_table_to_csv(&conn, "test", path).unwrap();

    assert_eq!(count, 2);
    assert!(path.exists());

    // Cleanup
    let _ = fs::remove_file(path);
}

#[test]
fn test_json_export() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE test (id INTEGER, name TEXT)", [])
        .unwrap();
    conn.execute("INSERT INTO test VALUES (1, 'Alice')", [])
        .unwrap();

    let path = Path::new("/tmp/test_export.json");
    let count = export_table_to_json(&conn, "test", path).unwrap();

    assert_eq!(count, 1);
    assert!(path.exists());

    // Cleanup
    let _ = fs::remove_file(path);
}

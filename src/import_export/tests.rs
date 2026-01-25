use std::fs;

use rusqlite::Connection;

use super::*;

#[test]
fn test_generate_sql_dump_empty() {
    let conn = Connection::open_in_memory().unwrap();
    let dump = generate_sql_dump(&conn, None, true).unwrap();

    assert!(dump.contains("PRAGMA foreign_keys=OFF;"));
    assert!(dump.contains("BEGIN TRANSACTION;"));
    assert!(dump.contains("COMMIT;"));
}

#[test]
fn test_generate_sql_dump_with_table() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT)", [])
        .unwrap();
    conn.execute("INSERT INTO users (name) VALUES ('Alice')", [])
        .unwrap();
    conn.execute("INSERT INTO users (name) VALUES ('Bob')", [])
        .unwrap();

    let dump = generate_sql_dump(&conn, None, true).unwrap();

    assert!(dump.contains("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT)"));
    assert!(dump.contains("INSERT INTO \"users\" VALUES (1, 'Alice')"));
    assert!(dump.contains("INSERT INTO \"users\" VALUES (2, 'Bob')"));
}

#[test]
fn test_generate_sql_dump_with_quotes() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE \"my table\" (val TEXT)", [])
        .unwrap();
    conn.execute(
        "INSERT INTO \"my table\" (val) VALUES ('it''s a quote')",
        [],
    )
    .unwrap();

    let dump = generate_sql_dump(&conn, None, true).unwrap();

    assert!(dump.contains("CREATE TABLE \"my table\" (val TEXT)"));
    assert!(dump.contains("INSERT INTO \"my table\" VALUES ('it''s a quote')"));
}

#[test]
fn test_generate_sql_dump_specific_tables() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE t1 (id INTEGER)", []).unwrap();
    conn.execute("CREATE TABLE t2 (id INTEGER)", []).unwrap();

    let dump = generate_sql_dump(&conn, Some(&["t1".to_string()]), true).unwrap();

    assert!(dump.contains("CREATE TABLE t1"));
    assert!(!dump.contains("CREATE TABLE t2"));
}

#[test]
fn test_generate_sql_dump_no_data() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE t1 (id INTEGER)", []).unwrap();
    conn.execute("INSERT INTO t1 VALUES (1)", []).unwrap();

    let dump = generate_sql_dump(&conn, None, false).unwrap();

    assert!(dump.contains("CREATE TABLE t1"));
    assert!(!dump.contains("INSERT INTO t1"));
}

#[test]
fn test_import_csv() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute(
        "CREATE TABLE users (id INTEGER, name TEXT, age INTEGER)",
        [],
    )
    .unwrap();

    let csv_content = "id,name,age\n1,Alice,30\n2,Bob,25\n";
    let temp_file = "test_import.csv";
    fs::write(temp_file, csv_content).unwrap();

    let result = import_csv(&conn, temp_file, "users");

    // Clean up
    let _ = fs::remove_file(temp_file);

    result.unwrap();

    let mut stmt = conn
        .prepare("SELECT name, age FROM users ORDER BY id")
        .unwrap();
    let mut rows = stmt.query([]).unwrap();

    let row1 = rows.next().unwrap().unwrap();
    let name1: String = row1.get(0).unwrap();
    let age1: i32 = row1.get(1).unwrap();
    assert_eq!(name1, "Alice");
    assert_eq!(age1, 30);

    let row2 = rows.next().unwrap().unwrap();

    let name2: String = row2.get(0).unwrap();

    let age2: i32 = row2.get(1).unwrap();

    assert_eq!(name2, "Bob");

    assert_eq!(age2, 25);
}

#[test]

fn test_import_csv_different_order() {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute(
        "CREATE TABLE users (id INTEGER, name TEXT, age INTEGER)",
        [],
    )
    .unwrap();

    // CSV has columns in different order than table

    let csv_content = "age,id,name\n30,1,Alice\n25,2,Bob\n";

    let temp_file = "test_import_order.csv";

    fs::write(temp_file, csv_content).unwrap();

    let result = import_csv(&conn, temp_file, "users");

    // Clean up

    let _ = fs::remove_file(temp_file);

    result.unwrap();

    let mut stmt = conn
        .prepare("SELECT name, age FROM users ORDER BY id")
        .unwrap();

    let mut rows = stmt.query([]).unwrap();

    let row1 = rows.next().unwrap().unwrap();

    assert_eq!(row1.get::<_, String>(0).unwrap(), "Alice");

    assert_eq!(row1.get::<_, i32>(1).unwrap(), 30);
}

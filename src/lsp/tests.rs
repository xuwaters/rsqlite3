use super::*;

// ============================================================================
// Test Helpers
// ============================================================================

fn create_test_service() -> SqlLspService {
    SqlLspService::with_cache(
        vec![
            "users".to_string(),
            "orders".to_string(),
            "products".to_string(),
        ],
        vec![
            (
                "users".to_string(),
                "id".to_string(),
                "INTEGER".to_string(),
                true,
                false,
            ),
            (
                "users".to_string(),
                "name".to_string(),
                "TEXT".to_string(),
                false,
                false,
            ),
            (
                "users".to_string(),
                "email".to_string(),
                "TEXT".to_string(),
                false,
                true,
            ),
            (
                "orders".to_string(),
                "id".to_string(),
                "INTEGER".to_string(),
                true,
                false,
            ),
            (
                "orders".to_string(),
                "user_id".to_string(),
                "INTEGER".to_string(),
                false,
                false,
            ),
            (
                "orders".to_string(),
                "total".to_string(),
                "REAL".to_string(),
                false,
                true,
            ),
            (
                "products".to_string(),
                "id".to_string(),
                "INTEGER".to_string(),
                true,
                false,
            ),
            (
                "products".to_string(),
                "name".to_string(),
                "TEXT".to_string(),
                false,
                false,
            ),
            (
                "products".to_string(),
                "price".to_string(),
                "REAL".to_string(),
                false,
                true,
            ),
        ],
    )
}

fn create_test_db() -> rusqlite::Connection {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    conn.execute(
        "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT)",
        [],
    )
    .unwrap();
    conn.execute(
        "CREATE TABLE orders (id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL, total REAL)",
        [],
    )
    .unwrap();
    conn
}

// ============================================================================
// Position & Range Tests
// ============================================================================

#[test]
fn test_position_new() {
    let pos = Position::new(5, 10);
    assert_eq!(pos.line, 5);
    assert_eq!(pos.character, 10);
}

#[test]
fn test_range_on_line() {
    let range = Range::on_line(3, 5, 15);
    assert_eq!(range.start.line, 3);
    assert_eq!(range.start.character, 5);
    assert_eq!(range.end.line, 3);
    assert_eq!(range.end.character, 15);
}

// ============================================================================
// Completion Item Tests
// ============================================================================

#[test]
fn test_completion_item_keyword() {
    let item = CompletionItem::keyword("SELECT");
    assert_eq!(item.label, "SELECT");
    assert_eq!(item.kind, CompletionItemKind::Keyword);
    assert!(item.detail.is_none());
}

#[test]
fn test_completion_item_table() {
    let item = CompletionItem::table("users");
    assert_eq!(item.label, "users");
    assert_eq!(item.kind, CompletionItemKind::Table);
    assert_eq!(item.detail, Some("table".to_string()));
}

#[test]
fn test_completion_item_column() {
    let item = CompletionItem::column("id", "users", "INTEGER");
    assert_eq!(item.label, "id");
    assert_eq!(item.kind, CompletionItemKind::Column);
    assert_eq!(item.detail, Some("INTEGER (users)".to_string()));
}

#[test]
fn test_completion_item_function() {
    let item = CompletionItem::function("COUNT", Some("COUNT(expr) - Count rows"));
    assert_eq!(item.label, "COUNT");
    assert_eq!(item.kind, CompletionItemKind::Function);
    assert_eq!(item.detail, Some("COUNT(expr) - Count rows".to_string()));
}

// ============================================================================
// SqlLspService Tests
// ============================================================================

#[test]
fn test_service_new() {
    let service = SqlLspService::new();
    assert!(service.cached_tables.is_empty());
    assert!(service.cached_columns.is_empty());
}

#[test]
fn test_service_refresh_schema() {
    let conn = create_test_db();
    let mut service = SqlLspService::new();
    service.refresh_schema(&conn).unwrap();

    assert_eq!(service.cached_tables.len(), 2);
    assert!(service.cached_tables.contains(&"users".to_string()));
    assert!(service.cached_tables.contains(&"orders".to_string()));
}

#[test]
fn test_service_get_tables() {
    let service = create_test_service();
    let tables = service.get_tables();
    assert_eq!(tables.len(), 3);
    assert!(tables.contains(&"users".to_string()));
}

#[test]
fn test_service_get_columns() {
    let service = create_test_service();
    let columns = service.get_columns("users");
    assert_eq!(columns.len(), 3);
    assert!(columns.contains(&("id", "INTEGER")));
    assert!(columns.contains(&("name", "TEXT")));
}

// ============================================================================
// Completion Tests
// ============================================================================

#[test]
fn test_completion_after_from() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM u", Position::new(0, 15));

    // Should suggest tables starting with 'u'
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"users"));
    assert!(!labels.contains(&"orders")); // doesn't start with 'u'
}

#[test]
fn test_completion_after_select() {
    let service = create_test_service();
    let completions = service.completion("SELECT i", Position::new(0, 8));

    // Should suggest columns starting with 'i'
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"id"));
}

#[test]
fn test_completion_keywords() {
    let service = create_test_service();
    let completions = service.completion("SEL", Position::new(0, 3));

    // Should suggest SELECT keyword
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"SELECT"));
}

#[test]
fn test_completion_functions() {
    let service = create_test_service();
    let completions = service.completion("SELECT COU", Position::new(0, 10));

    // Should suggest COUNT function
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"COUNT"));
}

#[test]
fn test_completion_case_insensitive() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM Us", Position::new(0, 16));

    // Should match 'users' even with different case
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"users"));
}

#[test]
fn test_completion_after_where() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users WHERE n", Position::new(0, 27));

    // Should suggest columns starting with 'n'
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"name"));
}

#[test]
fn test_completion_after_join() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users JOIN o", Position::new(0, 26));

    // Should suggest tables starting with 'o'
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"orders"));
}

#[test]
fn test_extract_tables_aliases() {
    let service = create_test_service();

    // Simple FROM
    let aliases = service.extract_tables_aliases("SELECT * FROM users");
    assert!(aliases.contains_key("users"));

    // Alias with AS
    let aliases = service.extract_tables_aliases("SELECT * FROM users AS u");
    assert_eq!(aliases.get("u"), Some(&"users".to_string()));

    // Alias without AS
    let aliases = service.extract_tables_aliases("SELECT * FROM users u");
    assert_eq!(aliases.get("u"), Some(&"users".to_string()));

    // Multiple tables
    let aliases =
        service.extract_tables_aliases("SELECT * FROM users u JOIN orders o ON u.id = o.user_id");
    assert_eq!(aliases.get("u"), Some(&"users".to_string()));
    assert_eq!(aliases.get("o"), Some(&"orders".to_string()));
}

#[test]
fn test_completion_dot_alias() {
    let service = create_test_service();

    // User types "u."
    let completions = service.completion("SELECT u. FROM users u", Position::new(0, 9));

    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should contain users columns
    assert!(labels.contains(&"name"));
    assert!(labels.contains(&"email"));

    // Should NOT contain orders columns (unless they share names, but 'total' is unique to orders in test data)
    assert!(!labels.contains(&"total"));
}

#[test]
fn test_completion_dot_table_name() {
    let service = create_test_service();

    // User types "users."
    let completions = service.completion("SELECT users. FROM users", Position::new(0, 13));

    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"name"));
    assert!(!labels.contains(&"total"));
}

#[test]
fn test_completion_context_filtered() {
    let service = create_test_service();

    // FROM users - should prioritize users columns
    let completions = service.completion("SELECT n FROM users", Position::new(0, 8));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();

    assert!(labels.contains(&"name")); // users.name

    // If we have "SELECT t FROM orders", and type t
    let completions = service.completion("SELECT t FROM orders", Position::new(0, 8));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();

    assert!(labels.contains(&"total")); // orders.total
                                        // Should not contain 'name' from users if strict, but our impl falls back or includes all if ambiguous.
                                        // In our impl: if relevant_tables is not empty, we filter.
                                        // "FROM orders" -> relevant_tables = ["orders"]
                                        // "users" is not relevant. So "name" (from users) should be excluded.
    assert!(!labels.contains(&"name"));
}

// ============================================================================
// Hover Tests
// ============================================================================

#[test]
fn test_hover_table() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM users", Position::new(0, 16));

    assert!(hover.is_some());
    let hover = hover.unwrap();
    assert!(hover.contents.contains("**Table: users**"));
    assert!(hover.contents.contains("id"));
    assert!(hover.contents.contains("name"));
}

#[test]
fn test_hover_column() {
    let service = create_test_service();
    let hover = service.hover("SELECT id FROM users", Position::new(0, 8));

    assert!(hover.is_some());
    let hover = hover.unwrap();
    assert!(hover.contents.contains("**Column: id**"));
}

#[test]
fn test_hover_keyword() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM users", Position::new(0, 3));

    assert!(hover.is_some());
    let hover = hover.unwrap();
    assert!(hover.contents.contains("**SQL Keyword:** SELECT"));
}

#[test]
fn test_hover_function() {
    let service = create_test_service();
    let hover = service.hover("SELECT COUNT(*) FROM users", Position::new(0, 9));

    assert!(hover.is_some());
    let hover = hover.unwrap();
    assert!(hover.contents.contains("**SQL Function**"));
    assert!(hover.contents.contains("COUNT"));
}

#[test]
fn test_hover_empty_position() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM users", Position::new(0, 7)); // on space

    // Should return None for whitespace
    assert!(hover.is_none());
}

// ============================================================================
// Diagnostics Tests
// ============================================================================

#[test]
fn test_diagnostics_valid_sql() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELECT * FROM users", &conn);

    assert!(diagnostics.is_empty());
}

#[test]
fn test_diagnostics_invalid_sql() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELEC * FROM users", &conn);

    assert!(!diagnostics.is_empty());
    assert_eq!(diagnostics[0].severity, DiagnosticSeverity::Error);
}

#[test]
fn test_diagnostics_unknown_table() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELECT * FROM nonexistent", &conn);

    assert!(!diagnostics.is_empty());
    assert!(diagnostics[0].message.contains("no such table"));
}

#[test]
fn test_diagnostics_multiple_statements() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELECT * FROM users; SELEC * FROM orders", &conn);

    // First statement is valid, second is invalid
    assert_eq!(diagnostics.len(), 1);
}

// ============================================================================
// Goto Definition Tests
// ============================================================================

#[test]
fn test_goto_definition_table() {
    let service = create_test_service();
    let location = service.goto_definition("SELECT * FROM users", Position::new(0, 16));

    assert!(location.is_some());
    let location = location.unwrap();
    assert_eq!(location.table_name, "users");
    assert!(location.column_name.is_none());
}

#[test]
fn test_goto_definition_column() {
    let service = create_test_service();
    let location = service.goto_definition("SELECT id FROM users", Position::new(0, 8));

    assert!(location.is_some());
    let location = location.unwrap();
    assert_eq!(location.table_name, "users");
    assert_eq!(location.column_name, Some("id".to_string()));
}

#[test]
fn test_goto_definition_unknown() {
    let service = create_test_service();
    let location = service.goto_definition("SELECT xyz FROM users", Position::new(0, 9));

    // 'xyz' is not a known symbol
    assert!(location.is_none());
}

// ============================================================================
// Position Conversion Tests
// ============================================================================

#[test]
fn test_position_to_offset_single_line() {
    let service = create_test_service();
    let text = "SELECT * FROM users";

    let offset = service.position_to_offset(text, Position::new(0, 7));
    assert_eq!(offset, 7);
}

#[test]
fn test_position_to_offset_multiline() {
    let service = create_test_service();
    let text = "SELECT *\nFROM users\nWHERE id = 1";

    // Line 1, char 5 should be "users" start
    let offset = service.position_to_offset(text, Position::new(1, 5));
    assert_eq!(&text[offset..offset + 5], "users");
}

#[test]
fn test_get_word_at_offset() {
    let service = create_test_service();
    let text = "SELECT * FROM users WHERE id = 1";

    let (start, word) = service.get_word_at_offset(text, 16); // middle of "users"
    assert_eq!(word, "users");
    assert_eq!(start, 14);
}

#[test]
fn test_get_word_at_offset_start() {
    let service = create_test_service();
    let text = "SELECT * FROM users";

    let (start, word) = service.get_word_at_offset(text, 0);
    assert_eq!(word, "SELECT");
    assert_eq!(start, 0);
}

// ============================================================================
// Integration Test
// ============================================================================

#[test]
fn test_full_workflow() {
    // Create database
    let conn = create_test_db();

    // Create and initialize service
    let mut service = SqlLspService::new();
    service.refresh_schema(&conn).unwrap();

    // Test completion
    let completions = service.completion("SELECT * FROM u", Position::new(0, 15));
    assert!(!completions.is_empty());

    // Test hover
    let hover = service.hover("SELECT * FROM users", Position::new(0, 16));
    assert!(hover.is_some());

    // Test diagnostics
    let diagnostics = service.diagnostics("SELECT * FROM users", &conn);
    assert!(diagnostics.is_empty());

    // Test goto definition
    let location = service.goto_definition("SELECT * FROM users", Position::new(0, 16));
    assert!(location.is_some());
}

// ============================================================================
// Regression Tests
// ============================================================================

#[test]
fn test_repro_where_missing_after_table() {
    let service = create_test_service();
    // "select * from student wh"
    // Cursor is at the end.
    // We expect "WHERE" to be in the suggestions.
    let completions = service.completion("select * from student wh", Position::new(0, 24));

    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();

    assert!(
        labels.contains(&"WHERE"),
        "WHERE should be suggested after 'select * from student wh'"
    );
}

#[test]
fn test_repro_insert_into_suggestion() {
    let service = create_test_service();
    // "INSERT "
    let completions = service.completion("INSERT ", Position::new(0, 7));

    // We want INTO to be the top suggestion, or at least present.
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();

    assert!(
        labels.contains(&"INTO"),
        "INTO should be suggested after 'INSERT '"
    );
}

#[test]
fn test_repro_select_star_fr_from() {
    let service = create_test_service();
    // "SELECT * FR"
    // We expect "FROM" to be suggested.
    let completions = service.completion("SELECT * FR", Position::new(0, 11));

    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();

    assert!(
        labels.contains(&"FROM"),
        "FROM should be suggested after 'SELECT * FR'"
    );
}

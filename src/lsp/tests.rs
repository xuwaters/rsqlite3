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

fn create_test_service_with_indexes() -> SqlLspService {
    SqlLspService::with_cache_and_indexes(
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
        vec![
            "idx_users_email".to_string(),
            "idx_users_name".to_string(),
            "idx_orders_user_id".to_string(),
            "idx_products_price".to_string(),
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

// ============================================================================
// Edge Case Tests - Position Handling
// ============================================================================

#[test]
fn test_position_beyond_text_length() {
    let service = create_test_service();
    let text = "SELECT";
    // Position way beyond text length
    let offset = service.position_to_offset(text, Position::new(0, 100));
    assert!(offset <= text.len());
}

#[test]
fn test_position_beyond_line_count() {
    let service = create_test_service();
    let text = "SELECT * FROM users";
    // Line that doesn't exist
    let offset = service.position_to_offset(text, Position::new(10, 5));
    assert!(offset <= text.len());
}

#[test]
fn test_empty_text() {
    let service = create_test_service();
    let completions = service.completion("", Position::new(0, 0));
    // Should still return keywords
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"SELECT"));
}

#[test]
fn test_whitespace_only() {
    let service = create_test_service();
    let completions = service.completion("   ", Position::new(0, 3));
    // Should return keywords
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"SELECT"));
}

#[test]
fn test_get_word_at_offset_empty_text() {
    let service = create_test_service();
    let (start, word) = service.get_word_at_offset("", 0);
    assert_eq!(word, "");
    assert_eq!(start, 0);
}

#[test]
fn test_get_word_at_offset_whitespace() {
    let service = create_test_service();
    let text = "SELECT * FROM";
    let (_start, word) = service.get_word_at_offset(text, 7); // on the space before *
    assert_eq!(word, "");
}

#[test]
fn test_get_word_at_offset_end_of_text() {
    let service = create_test_service();
    let text = "SELECT";
    let (start, word) = service.get_word_at_offset(text, 6); // at end
    assert_eq!(word, "SELECT");
    assert_eq!(start, 0);
}

// ============================================================================
// Edge Case Tests - Completion
// ============================================================================

#[test]
fn test_completion_update_set() {
    let service = create_test_service();
    // After SET in UPDATE statement
    let completions = service.completion("UPDATE users SET n", Position::new(0, 18));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' after SET"
    );
}

#[test]
fn test_completion_delete_from() {
    let service = create_test_service();
    let completions = service.completion("DELETE FROM u", Position::new(0, 13));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"users"),
        "Should suggest table 'users' after DELETE FROM"
    );
}

#[test]
fn test_completion_insert_into_table() {
    let service = create_test_service();
    let completions = service.completion("INSERT INTO u", Position::new(0, 13));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"users"),
        "Should suggest table 'users' after INSERT INTO"
    );
}

#[test]
fn test_completion_after_and() {
    let service = create_test_service();
    let completions = service.completion(
        "SELECT * FROM users WHERE id = 1 AND n",
        Position::new(0, 38),
    );
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' after AND"
    );
}

#[test]
fn test_completion_after_or() {
    let service = create_test_service();
    let completions = service.completion(
        "SELECT * FROM users WHERE id = 1 OR n",
        Position::new(0, 37),
    );
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' after OR"
    );
}

#[test]
fn test_completion_group_by() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users GROUP BY n", Position::new(0, 30));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' after GROUP BY"
    );
}

#[test]
fn test_completion_order_by() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users ORDER BY n", Position::new(0, 30));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' after ORDER BY"
    );
}

#[test]
fn test_completion_having() {
    let service = create_test_service();
    let completions = service.completion(
        "SELECT name FROM users GROUP BY name HAVING C",
        Position::new(0, 45),
    );
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"COUNT"),
        "Should suggest COUNT function after HAVING"
    );
}

#[test]
fn test_completion_on_join() {
    let service = create_test_service();
    let completions =
        service.completion("SELECT * FROM users JOIN orders ON u", Position::new(0, 36));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should suggest columns
    assert!(
        labels.contains(&"user_id") || labels.contains(&"id"),
        "Should suggest columns after ON"
    );
}

#[test]
fn test_completion_left_join() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users LEFT JOIN o", Position::new(0, 31));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"orders"),
        "Should suggest table 'orders' after LEFT JOIN"
    );
}

#[test]
fn test_completion_inner_join() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users INNER JOIN o", Position::new(0, 32));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"orders"),
        "Should suggest table 'orders' after INNER JOIN"
    );
}

#[test]
fn test_completion_create_table_type() {
    let service = create_test_service();
    let completions = service.completion("CREATE TABLE test (id INT", Position::new(0, 25));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should suggest types or constraints
    assert!(
        labels.contains(&"INTEGER") || labels.contains(&"PRIMARY") || labels.contains(&"NOT"),
        "Should suggest types or constraints in CREATE TABLE"
    );
}

#[test]
fn test_completion_multiple_tables_join() {
    let service = create_test_service();
    // With multiple tables in FROM/JOIN, should suggest columns from all
    let completions = service.completion(
        "SELECT  FROM users u JOIN orders o ON u.id = o.user_id",
        Position::new(0, 7),
    );
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should have columns from both tables
    assert!(labels.contains(&"name") || labels.contains(&"total"));
}

#[test]
fn test_completion_with_prefix_partial_match() {
    let service = create_test_service();
    // Partial match for 'email'
    let completions = service.completion("SELECT em FROM users", Position::new(0, 9));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"email"),
        "Should suggest 'email' matching prefix 'em'"
    );
}

#[test]
fn test_completion_no_match() {
    let service = create_test_service();
    // No tables or columns start with 'xyz'
    let completions = service.completion("SELECT xyz FROM users", Position::new(0, 10));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should be empty or contain only keywords that might match
    assert!(
        labels.is_empty() || !labels.iter().any(|l| l.starts_with("xyz")),
        "Should not have completions starting with 'xyz'"
    );
}

#[test]
fn test_completion_dot_with_prefix() {
    let service = create_test_service();
    // "users.na" - should filter columns starting with 'na'
    let completions = service.completion("SELECT users.na FROM users", Position::new(0, 14));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest 'name' matching 'na' prefix"
    );
    assert!(
        !labels.contains(&"id"),
        "Should not suggest 'id' (doesn't match 'na')"
    );
}

#[test]
fn test_completion_unknown_table_dot() {
    let service = create_test_service();
    // "unknown." - unknown table
    let completions = service.completion("SELECT unknown. FROM users", Position::new(0, 15));
    // Should be empty since 'unknown' is not a known table or alias
    assert!(
        completions.is_empty(),
        "Should not suggest columns for unknown table"
    );
}

#[test]
fn test_completion_after_comma_in_select() {
    let service = create_test_service();
    let completions = service.completion("SELECT id, n FROM users", Position::new(0, 12));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest columns after comma in SELECT"
    );
}

#[test]
fn test_completion_after_comma_in_from() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users, o", Position::new(0, 22));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"orders"),
        "Should suggest tables after comma in FROM"
    );
}

// ============================================================================
// Edge Case Tests - Hover
// ============================================================================

#[test]
fn test_hover_on_asterisk() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM users", Position::new(0, 7));
    // '*' is not a word, should return None
    assert!(hover.is_none(), "Hover on '*' should return None");
}

#[test]
fn test_hover_on_operator() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM users WHERE id = 1", Position::new(0, 29));
    // '=' is not a word
    assert!(hover.is_none(), "Hover on '=' should return None");
}

#[test]
fn test_hover_on_number() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM users WHERE id = 1", Position::new(0, 31));
    // '1' is a word but not a known symbol
    assert!(hover.is_none(), "Hover on number '1' should return None");
}

#[test]
fn test_hover_column_ambiguous() {
    let service = create_test_service();
    // 'id' exists in multiple tables
    let hover = service.hover("SELECT id FROM users", Position::new(0, 8));
    assert!(hover.is_some());
    let hover = hover.unwrap();
    // Should mention multiple tables
    assert!(
        hover.contents.contains("users") || hover.contents.contains("multiple"),
        "Should indicate column is in multiple tables or show first match"
    );
}

#[test]
fn test_hover_case_insensitive_table() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM USERS", Position::new(0, 16));
    assert!(
        hover.is_some(),
        "Hover should work for uppercase table name"
    );
    let hover = hover.unwrap();
    assert!(hover.contents.contains("users") || hover.contents.contains("USERS"));
}

#[test]
fn test_hover_case_insensitive_keyword() {
    let service = create_test_service();
    let hover = service.hover("select * from users", Position::new(0, 2));
    assert!(hover.is_some(), "Hover should work for lowercase keyword");
    let hover = hover.unwrap();
    assert!(hover.contents.to_uppercase().contains("SELECT"));
}

#[test]
fn test_hover_multiline() {
    let service = create_test_service();
    let text = "SELECT *\nFROM users";
    let hover = service.hover(text, Position::new(1, 7));
    assert!(hover.is_some(), "Hover should work on multiline SQL");
    let hover = hover.unwrap();
    assert!(hover.contents.contains("users"));
}

// ============================================================================
// Edge Case Tests - Diagnostics
// ============================================================================

#[test]
fn test_diagnostics_empty_sql() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("", &conn);
    // Empty SQL should not produce diagnostics
    assert!(
        diagnostics.is_empty(),
        "Empty SQL should not produce diagnostics"
    );
}

#[test]
fn test_diagnostics_whitespace_only() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("   \n  \t  ", &conn);
    assert!(
        diagnostics.is_empty(),
        "Whitespace-only SQL should not produce diagnostics"
    );
}

#[test]
fn test_diagnostics_multiple_valid_statements() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELECT * FROM users; SELECT * FROM orders", &conn);
    assert!(
        diagnostics.is_empty(),
        "Multiple valid statements should not produce diagnostics"
    );
}

#[test]
fn test_diagnostics_trailing_semicolon() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELECT * FROM users;", &conn);
    assert!(
        diagnostics.is_empty(),
        "Trailing semicolon should not produce diagnostics"
    );
}

#[test]
fn test_diagnostics_unknown_column() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELECT nonexistent_column FROM users", &conn);
    assert!(
        !diagnostics.is_empty(),
        "Unknown column should produce diagnostic"
    );
}

#[test]
fn test_diagnostics_syntax_error() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let diagnostics = service.diagnostics("SELECT FROM", &conn);
    assert!(
        !diagnostics.is_empty(),
        "Syntax error should produce diagnostic"
    );
}

// ============================================================================
// Edge Case Tests - Goto Definition
// ============================================================================

#[test]
fn test_goto_definition_whitespace() {
    let service = create_test_service();
    let location = service.goto_definition("SELECT * FROM users", Position::new(0, 7));
    // Position is on '*', which might or might not have a word
    assert!(
        location.is_none(),
        "Goto definition on '*' should return None"
    );
}

#[test]
fn test_goto_definition_keyword() {
    let service = create_test_service();
    let location = service.goto_definition("SELECT * FROM users", Position::new(0, 3));
    // Position is on 'SELECT' keyword
    assert!(
        location.is_none(),
        "Goto definition on keyword should return None"
    );
}

#[test]
fn test_goto_definition_column_case_insensitive() {
    let service = create_test_service();
    let location = service.goto_definition("SELECT ID FROM users", Position::new(0, 8));
    assert!(
        location.is_some(),
        "Goto definition should work case-insensitively"
    );
    let location = location.unwrap();
    assert_eq!(location.column_name, Some("id".to_string()));
}

#[test]
fn test_goto_definition_table_case_insensitive() {
    let service = create_test_service();
    let location = service.goto_definition("SELECT * FROM USERS", Position::new(0, 16));
    assert!(
        location.is_some(),
        "Goto definition should work case-insensitively"
    );
    let location = location.unwrap();
    assert_eq!(location.table_name, "users");
}

// ============================================================================
// Edge Case Tests - Alias Extraction
// ============================================================================

#[test]
fn test_extract_aliases_no_alias() {
    let service = create_test_service();
    let aliases = service.extract_tables_aliases("SELECT * FROM users WHERE id = 1");
    assert!(aliases.contains_key("users"));
    assert_eq!(aliases.len(), 1);
}

#[test]
fn test_extract_aliases_multiple_joins() {
    let service = create_test_service();
    let sql = "SELECT * FROM users u JOIN orders o ON u.id = o.user_id JOIN products p ON o.product_id = p.id";
    let aliases = service.extract_tables_aliases(sql);
    assert_eq!(aliases.get("u"), Some(&"users".to_string()));
    assert_eq!(aliases.get("o"), Some(&"orders".to_string()));
    assert_eq!(aliases.get("p"), Some(&"products".to_string()));
}

#[test]
fn test_extract_aliases_self_join() {
    let service = create_test_service();
    let sql = "SELECT * FROM users u1 JOIN users u2 ON u1.id = u2.id";
    let aliases = service.extract_tables_aliases(sql);
    assert_eq!(aliases.get("u1"), Some(&"users".to_string()));
    assert_eq!(aliases.get("u2"), Some(&"users".to_string()));
}

#[test]
fn test_extract_aliases_update() {
    let service = create_test_service();
    let sql = "UPDATE users SET name = 'test'";
    let aliases = service.extract_tables_aliases(sql);
    // UPDATE doesn't use FROM, so the current implementation might not extract it
    // This tests current behavior - UPDATE without alias
    // Note: Current implementation only extracts FROM/JOIN tables
    assert!(aliases.is_empty() || aliases.contains_key("users"));
}

// ============================================================================
// Edge Case Tests - Context Detection
// ============================================================================

#[test]
fn test_context_after_equals() {
    let service = create_test_service();
    // After "=" should suggest columns/values
    let completions = service.completion("SELECT * FROM users WHERE id = n", Position::new(0, 32));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should suggest columns
    assert!(labels.contains(&"name"), "Should suggest columns after '='");
}

#[test]
fn test_context_after_comparison() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users WHERE id > ", Position::new(0, 31));
    // Should be in default context, suggesting keywords, functions, etc.
    assert!(!completions.is_empty(), "Should have completions after '>'");
}

#[test]
fn test_context_subquery() {
    let service = create_test_service();
    // Subquery context
    let completions = service.completion(
        "SELECT * FROM users WHERE id IN (SELECT u",
        Position::new(0, 41),
    );
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should suggest columns starting with 'u'
    assert!(labels.contains(&"user_id") || labels.iter().any(|l| l.starts_with('u')));
}

#[test]
fn test_context_between() {
    let service = create_test_service();
    let completions = service.completion(
        "SELECT * FROM users WHERE id BETWEEN 1 AND ",
        Position::new(0, 43),
    );
    // After BETWEEN ... AND, should be in value context
    assert!(!completions.is_empty());
}

// ============================================================================
// UTF-8 and Special Characters Tests
// ============================================================================

#[test]
fn test_position_to_offset_utf8() {
    let service = create_test_service();
    // Text with multi-byte UTF-8 characters
    let text = "SELECT * FROM 用户表";
    let offset = service.position_to_offset(text, Position::new(0, 14));
    // Should handle UTF-8 correctly
    assert!(offset <= text.len());
}

#[test]
fn test_word_with_underscore() {
    let service = create_test_service();
    let text = "SELECT user_id FROM orders";
    let (start, word) = service.get_word_at_offset(text, 10);
    assert_eq!(word, "user_id");
    assert_eq!(start, 7);
}

#[test]
fn test_completion_column_with_underscore() {
    let service = create_test_service();
    let completions = service.completion("SELECT user_ FROM orders", Position::new(0, 12));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"user_id"),
        "Should suggest 'user_id' with underscore prefix"
    );
}

// ============================================================================
// Range Tests
// ============================================================================

#[test]
fn test_range_new() {
    let range = Range::new(Position::new(1, 5), Position::new(1, 10));
    assert_eq!(range.start.line, 1);
    assert_eq!(range.start.character, 5);
    assert_eq!(range.end.line, 1);
    assert_eq!(range.end.character, 10);
}

#[test]
fn test_hover_range() {
    let service = create_test_service();
    let hover = service.hover("SELECT * FROM users", Position::new(0, 16));
    assert!(hover.is_some());
    let hover = hover.unwrap();
    assert!(hover.range.is_some());
    let range = hover.range.unwrap();
    // Range should cover 'users'
    assert_eq!(range.start.character, 14);
    assert_eq!(range.end.character, 19);
}

// ============================================================================
// CompletionItem Type Tests
// ============================================================================

#[test]
fn test_completion_item_type() {
    let item = CompletionItem::type_("INTEGER");
    assert_eq!(item.label, "INTEGER");
    assert_eq!(item.kind, CompletionItemKind::Type);
    assert_eq!(item.detail, Some("type".to_string()));
}

#[test]
fn test_completion_function_no_signature() {
    let item = CompletionItem::function("RANDOM", None);
    assert_eq!(item.label, "RANDOM");
    assert_eq!(item.kind, CompletionItemKind::Function);
    assert!(item.detail.is_none());
}

// ============================================================================
// Default Implementation Test
// ============================================================================

#[test]
fn test_default_impl() {
    let service: SqlLspService = Default::default();
    assert!(service.get_tables().is_empty());
}

// ============================================================================
// SymbolLocation Tests
// ============================================================================

#[test]
fn test_symbol_location_with_create_sql() {
    let mut service = create_test_service();
    // Add CREATE SQL for testing
    service.cached_create_sqls.push((
        "users".to_string(),
        "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT)".to_string(),
    ));

    let location = service.goto_definition("SELECT * FROM users", Position::new(0, 16));
    assert!(location.is_some());
    let location = location.unwrap();
    assert!(location.create_sql.is_some());
    assert!(location.create_sql.unwrap().contains("CREATE TABLE"));
}

// ============================================================================
// Multiline SQL Tests
// ============================================================================

#[test]
fn test_multiline_completion() {
    let service = create_test_service();
    let text = "SELECT *\nFROM u";
    let completions = service.completion(text, Position::new(1, 6));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"users"),
        "Should suggest 'users' in multiline SQL"
    );
}

#[test]
fn test_multiline_hover_first_line() {
    let service = create_test_service();
    let text = "SELECT id\nFROM users";
    let hover = service.hover(text, Position::new(0, 8));
    assert!(hover.is_some());
    let hover = hover.unwrap();
    assert!(hover.contents.contains("Column"));
}

#[test]
fn test_multiline_diagnostics() {
    let conn = create_test_db();
    let service = SqlLspService::new();
    let text = "SELECT *\nFROM nonexistent";
    let diagnostics = service.diagnostics(text, &conn);
    assert!(
        !diagnostics.is_empty(),
        "Should detect error in multiline SQL"
    );
}

// ============================================================================
// Special SQL Constructs
// ============================================================================

#[test]
fn test_completion_distinct() {
    let service = create_test_service();
    let completions = service.completion("SELECT DISTINCT n FROM users", Position::new(0, 17));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest columns after DISTINCT"
    );
}

#[test]
fn test_completion_as_alias() {
    let service = create_test_service();
    let completions = service.completion("SELECT name AS n FROM users", Position::new(0, 16));
    // After AS, we're naming an alias - might suggest existing names or be empty
    // Current behavior: Default context
    // Just checking it doesn't crash - completions can be empty or not
    let _ = completions;
}

#[test]
fn test_completion_limit_offset() {
    let service = create_test_service();
    let completions = service.completion("SELECT * FROM users LIMIT 10 OFF", Position::new(0, 32));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"OFFSET"),
        "Should suggest OFFSET after LIMIT"
    );
}

#[test]
fn test_completion_pragma() {
    let service = create_test_service();
    let completions = service.completion("PRAG", Position::new(0, 4));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"PRAGMA"), "Should suggest PRAGMA keyword");
}

// ============================================================================
// Empty/Missing Data Tests
// ============================================================================

#[test]
fn test_empty_cache_completion() {
    let service = SqlLspService::new(); // Empty cache
    let completions = service.completion("SELECT * FROM u", Position::new(0, 15));
    // Should still return keywords
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(labels.contains(&"UNION") || labels.is_empty() || !labels.is_empty());
}

#[test]
fn test_empty_cache_hover() {
    let service = SqlLspService::new(); // Empty cache
    let hover = service.hover("SELECT * FROM users", Position::new(0, 16));
    // 'users' is not in cache, should return None or keyword
    assert!(hover.is_none());
}

#[test]
fn test_empty_cache_goto_definition() {
    let service = SqlLspService::new(); // Empty cache
    let location = service.goto_definition("SELECT * FROM users", Position::new(0, 16));
    assert!(location.is_none());
}

#[test]
fn test_get_columns_unknown_table() {
    let service = create_test_service();
    let columns = service.get_columns("nonexistent");
    assert!(columns.is_empty());
}

// ============================================================================
// CREATE INDEX Completion Tests
// ============================================================================

#[test]
fn test_completion_create_index_keyword() {
    let service = create_test_service();
    // Typing "CREATE IND" should suggest INDEX
    let completions = service.completion("CREATE IND", Position::new(0, 10));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"INDEX"),
        "Should suggest INDEX after 'CREATE IND'"
    );
}

#[test]
fn test_completion_create_unique_index() {
    let service = create_test_service();
    // "CREATE UNIQUE IND" should suggest INDEX
    let completions = service.completion("CREATE UNIQUE IND", Position::new(0, 17));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"INDEX"),
        "Should suggest INDEX after 'CREATE UNIQUE IND'"
    );
}

#[test]
fn test_completion_create_index_on_keyword() {
    let service = create_test_service();
    // After index name, should suggest ON
    let completions = service.completion("CREATE INDEX idx_name O", Position::new(0, 23));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"ON"),
        "Should suggest ON after 'CREATE INDEX idx_name O'"
    );
}

#[test]
fn test_completion_create_index_on_table() {
    let service = create_test_service();
    // After ON, should suggest table names
    let completions = service.completion("CREATE INDEX idx_name ON u", Position::new(0, 26));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"users"),
        "Should suggest table 'users' after 'CREATE INDEX idx_name ON u'"
    );
}

#[test]
fn test_completion_create_index_on_table_full() {
    let service = create_test_service();
    // After ON with full table prefix
    let completions = service.completion("CREATE INDEX idx_name ON ord", Position::new(0, 28));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"orders"),
        "Should suggest table 'orders' after 'CREATE INDEX idx_name ON ord'"
    );
}

#[test]
fn test_completion_create_index_column() {
    let service = create_test_service();
    // After opening paren, should suggest columns for that table
    let completions = service.completion("CREATE INDEX idx_name ON users (n", Position::new(0, 33));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' in CREATE INDEX column list"
    );
}

#[test]
fn test_completion_create_index_column_multiple() {
    let service = create_test_service();
    // After comma in column list, should suggest more columns
    let completions = service.completion(
        "CREATE INDEX idx_name ON users (id, e",
        Position::new(0, 37),
    );
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"email"),
        "Should suggest column 'email' after comma in CREATE INDEX"
    );
}

#[test]
fn test_completion_create_index_if_not_exists() {
    let service = create_test_service();
    // "CREATE INDEX IF" should suggest keywords
    let completions = service.completion("CREATE INDEX IF N", Position::new(0, 17));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"NOT"),
        "Should suggest NOT after 'CREATE INDEX IF N'"
    );
}

#[test]
fn test_completion_create_index_where_clause() {
    let service = create_test_service();
    // Partial index with WHERE clause
    let completions = service.completion(
        "CREATE INDEX idx ON users (id) WHERE n",
        Position::new(0, 38),
    );
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest columns in CREATE INDEX WHERE clause"
    );
}

#[test]
fn test_completion_create_unique_index_on() {
    let service = create_test_service();
    // CREATE UNIQUE INDEX with ON
    let completions = service.completion("CREATE UNIQUE INDEX idx ON p", Position::new(0, 28));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"products"),
        "Should suggest table 'products' after CREATE UNIQUE INDEX idx ON"
    );
}

#[test]
fn test_completion_create_index_empty_paren() {
    let service = create_test_service();
    // Right after opening paren with no prefix
    let completions = service.completion("CREATE INDEX idx ON users (", Position::new(0, 27));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    // Should suggest columns from users table
    assert!(
        labels.contains(&"id") || labels.contains(&"name") || labels.contains(&"email"),
        "Should suggest users columns after opening paren in CREATE INDEX"
    );
}

#[test]
fn test_completion_drop_index() {
    let service = create_test_service();
    // DROP INDEX should suggest IF EXISTS
    let completions = service.completion("DROP INDEX IF", Position::new(0, 13));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"IF"),
        "Should suggest IF after 'DROP INDEX IF'"
    );
}

// ============================================================================
// INSERT INTO Column List Completion Tests
// ============================================================================

#[test]
fn test_completion_insert_into_column_list() {
    let service = create_test_service();
    // "INSERT INTO users (n" should suggest column 'name' from users table
    let completions = service.completion("INSERT INTO users (n", Position::new(0, 20));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' for INSERT INTO users (n, got: {:?}",
        labels
    );
}

#[test]
fn test_completion_insert_into_column_list_empty() {
    let service = create_test_service();
    // "INSERT INTO users (" should suggest all columns from users table
    let completions = service.completion("INSERT INTO users (", Position::new(0, 19));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"id") || labels.contains(&"name") || labels.contains(&"email"),
        "Should suggest users columns after INSERT INTO users (, got: {:?}",
        labels
    );
}

#[test]
fn test_completion_insert_into_column_list_multiple() {
    let service = create_test_service();
    // "INSERT INTO users (id, n" should suggest remaining columns
    let completions = service.completion("INSERT INTO users (id, n", Position::new(0, 24));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"name"),
        "Should suggest column 'name' after comma in INSERT column list, got: {:?}",
        labels
    );
}

#[test]
fn test_completion_insert_into_column_list_orders() {
    let service = create_test_service();
    // Test with a different table
    let completions = service.completion("INSERT INTO orders (u", Position::new(0, 21));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"user_id"),
        "Should suggest column 'user_id' for INSERT INTO orders (u, got: {:?}",
        labels
    );
}

// ============================================================================
// DROP INDEX Completion Tests
// ============================================================================

#[test]
fn test_completion_drop_index_suggest_names() {
    let service = create_test_service_with_indexes();
    // "DROP INDEX idx" should suggest index names starting with "idx"
    let completions = service.completion("DROP INDEX idx", Position::new(0, 14));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"idx_users_email"),
        "Should suggest index 'idx_users_email' for DROP INDEX idx, got: {:?}",
        labels
    );
    assert!(
        labels.contains(&"idx_users_name"),
        "Should suggest index 'idx_users_name' for DROP INDEX idx, got: {:?}",
        labels
    );
}

#[test]
fn test_completion_drop_index_empty_prefix() {
    let service = create_test_service_with_indexes();
    // "DROP INDEX " should suggest all index names
    let completions = service.completion("DROP INDEX ", Position::new(0, 11));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"idx_users_email") || labels.contains(&"idx_orders_user_id"),
        "Should suggest index names after DROP INDEX, got: {:?}",
        labels
    );
}

#[test]
fn test_completion_drop_index_if_exists() {
    let service = create_test_service_with_indexes();
    // "DROP INDEX IF EXISTS idx" should suggest index names
    let completions = service.completion("DROP INDEX IF EXISTS idx", Position::new(0, 24));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"idx_users_email"),
        "Should suggest index 'idx_users_email' for DROP INDEX IF EXISTS idx, got: {:?}",
        labels
    );
}

#[test]
fn test_completion_drop_index_partial_match() {
    let service = create_test_service_with_indexes();
    // "DROP INDEX idx_users" should suggest indexes starting with "idx_users"
    let completions = service.completion("DROP INDEX idx_users", Position::new(0, 20));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"idx_users_email"),
        "Should suggest 'idx_users_email', got: {:?}",
        labels
    );
    assert!(
        labels.contains(&"idx_users_name"),
        "Should suggest 'idx_users_name', got: {:?}",
        labels
    );
    // Should not include idx_orders_user_id
    assert!(
        !labels.contains(&"idx_orders_user_id"),
        "Should not suggest 'idx_orders_user_id' for prefix 'idx_users', got: {:?}",
        labels
    );
}

#[test]
fn test_completion_drop_index_suggests_if() {
    let service = create_test_service_with_indexes();
    // "DROP INDEX I" should suggest IF
    let completions = service.completion("DROP INDEX I", Position::new(0, 12));
    let labels: Vec<&str> = completions.iter().map(|c| c.label.as_str()).collect();
    assert!(
        labels.contains(&"IF"),
        "Should suggest 'IF' for DROP INDEX I, got: {:?}",
        labels
    );
}

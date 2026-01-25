use super::*;

/// Helper to create a test completer with sample data
fn create_test_completer() -> SqlCompleter {
    SqlCompleter::with_cache(
        ":memory:".to_string(),
        vec![
            "users".to_string(),
            "orders".to_string(),
            "products".to_string(),
        ],
        vec![
            ("users".to_string(), "id".to_string()),
            ("users".to_string(), "name".to_string()),
            ("users".to_string(), "email".to_string()),
            ("orders".to_string(), "id".to_string()),
            ("orders".to_string(), "user_id".to_string()),
            ("orders".to_string(), "total".to_string()),
        ],
    )
}

// ===================
// get_sql_keywords tests
// ===================

#[test]
fn test_get_sql_keywords() {
    let keywords = SqlCompleter::get_sql_keywords();
    assert!(keywords.contains(&"SELECT"));
    assert!(keywords.contains(&"FROM"));
    assert!(keywords.contains(&"WHERE"));
    assert!(keywords.contains(&"INSERT"));
    assert!(keywords.contains(&"UPDATE"));
    assert!(keywords.contains(&"DELETE"));
    assert!(keywords.contains(&"CREATE"));
    assert!(keywords.contains(&"DROP"));
}

// ===================
// get_dot_commands tests
// ===================

#[test]
fn test_get_dot_commands() {
    let commands = SqlCompleter::get_dot_commands();
    assert!(commands.contains(&".help"));
    assert!(commands.contains(&".quit"));
    assert!(commands.contains(&".exit"));
    assert!(commands.contains(&".tables"));
    assert!(commands.contains(&".schema"));
    assert!(commands.contains(&".mode"));
    assert!(commands.contains(&".headers"));
}

// ===================
// get_output_modes tests
// ===================

#[test]
fn test_get_output_modes() {
    let modes = SqlCompleter::get_output_modes();
    assert!(modes.contains(&"list"));
    assert!(modes.contains(&"csv"));
    assert!(modes.contains(&"column"));
    assert!(modes.contains(&"json"));
    assert!(modes.contains(&"line"));
    assert!(modes.contains(&"table"));
    assert!(modes.contains(&"markdown"));
}

// ===================
// get_context_completions tests (via LSP)
// ===================

#[test]
fn test_context_completions_empty() {
    let completer = create_test_completer();
    let completions = completer.get_context_completions("", 0);
    // LSP returns default completions (keywords + tables) for empty input
    // This is valid behavior for autocomplete
    assert!(completions.contains(&"SELECT".to_string()));
}

#[test]
fn test_context_completions_dot_command() {
    let completer = create_test_completer();
    let completions = completer.get_context_completions(".h", 2);

    // Should return all dot commands (unfiltered at this level)
    assert!(completions.contains(&".help".to_string()));
    assert!(completions.contains(&".headers".to_string()));
}

#[test]
fn test_context_completions_dot_mode_arg() {
    let completer = create_test_completer();
    let completions = completer.get_context_completions(".mode ", 6);

    // Should suggest output modes
    assert!(completions.contains(&"list".to_string()));
    assert!(completions.contains(&"csv".to_string()));
    assert!(completions.contains(&"json".to_string()));
}

#[test]
fn test_context_completions_dot_headers_arg() {
    let completer = create_test_completer();
    let completions = completer.get_context_completions(".headers ", 9);

    // Should suggest on/off
    assert!(completions.contains(&"on".to_string()));
    assert!(completions.contains(&"off".to_string()));
}

#[test]
fn test_context_completions_dot_timer_arg() {
    let completer = create_test_completer();
    let completions = completer.get_context_completions(".timer ", 7);

    // Should suggest on/off
    assert!(completions.contains(&"on".to_string()));
    assert!(completions.contains(&"off".to_string()));
}

#[test]
fn test_context_completions_dot_schema_arg() {
    let completer = create_test_completer();
    let completions = completer.get_context_completions(".schema ", 8);

    // Should suggest table names
    assert!(completions.contains(&"users".to_string()));
    assert!(completions.contains(&"orders".to_string()));
    assert!(completions.contains(&"products".to_string()));
}

#[test]
fn test_context_completions_dot_dump_arg() {
    let completer = create_test_completer();
    let completions = completer.get_context_completions(".dump ", 6);

    // Should suggest table names
    assert!(completions.contains(&"users".to_string()));
    assert!(completions.contains(&"orders".to_string()));
}

#[test]
fn test_context_completions_after_from() {
    let completer = create_test_completer();
    // When typing a partial word after FROM, LSP filters by prefix "u"
    let completions = completer.get_context_completions("SELECT * FROM u", 15);

    // Should suggest tables starting with 'u'
    assert!(completions.contains(&"users".to_string()));

    // Should not contain SQL keywords (context-specific)
    assert!(!completions.contains(&"SELECT".to_string()));
}

#[test]
fn test_context_completions_after_from_space() {
    let completer = create_test_completer();
    // When just a space after FROM (no partial word)
    let completions = completer.get_context_completions("SELECT * FROM ", 14);

    // Should suggest all tables (empty prefix)
    assert!(completions.contains(&"users".to_string()));
    assert!(completions.contains(&"orders".to_string()));
}

#[test]
fn test_context_completions_after_join() {
    let completer = create_test_completer();
    // Typing partial word after JOIN
    let completions = completer.get_context_completions("SELECT * FROM users JOIN o", 26);

    // Should suggest tables starting with 'o'
    assert!(completions.contains(&"orders".to_string()));
}

#[test]
fn test_context_completions_after_update() {
    let completer = create_test_completer();
    // Typing partial word after UPDATE
    let completions = completer.get_context_completions("UPDATE u", 8);

    // Should suggest tables starting with 'u'
    assert!(completions.contains(&"users".to_string()));
}

#[test]
fn test_context_completions_after_into() {
    let completer = create_test_completer();
    // Typing partial word after INTO
    let completions = completer.get_context_completions("INSERT INTO u", 13);

    // Should suggest tables starting with 'u'
    assert!(completions.contains(&"users".to_string()));
}

#[test]
fn test_context_completions_after_select() {
    let completer = create_test_completer();
    // Typing partial word after SELECT - LSP filters by prefix "i"
    let completions = completer.get_context_completions("SELECT i", 8);

    // Should suggest column names starting with 'i'
    assert!(completions.contains(&"id".to_string()));

    // Should not contain columns not starting with 'i'
    assert!(!completions.contains(&"name".to_string()));
}

#[test]
fn test_context_completions_after_where() {
    let completer = create_test_completer();
    // Typing partial word after WHERE - LSP filters by prefix "i"
    let completions = completer.get_context_completions("SELECT * FROM users WHERE i", 27);

    // Should suggest column names starting with 'i'
    assert!(completions.contains(&"id".to_string()));
}

#[test]
fn test_context_completions_default_sql() {
    let completer = create_test_completer();
    // LSP filters by prefix "SEL"
    let completions = completer.get_context_completions("SEL", 3);

    // Should include SELECT keyword (matches prefix)
    assert!(completions.contains(&"SELECT".to_string()));

    // FROM doesn't match "SEL" prefix
    assert!(!completions.contains(&"FROM".to_string()));
}

// ===================
// Complete function tests (with filtering)
// ===================

#[test]
fn test_complete_filters_by_prefix() {
    let completer = create_test_completer();
    let history = rustyline::history::DefaultHistory::new();
    let ctx = rustyline::Context::new(&history);

    // Use "SELECT * FROM us" to get table completions
    let (start, matches) = completer.complete("SELECT * FROM us", 16, &ctx).unwrap();

    // Should find 'users' table
    assert_eq!(start, 14); // 'us' starts at position 14
    assert!(matches.iter().any(|p| p.replacement == "users"));
}

#[test]
fn test_complete_case_insensitive() {
    let completer = create_test_completer();
    let history = rustyline::history::DefaultHistory::new();
    let ctx = rustyline::Context::new(&history);

    let (_, matches) = completer.complete("sel", 3, &ctx).unwrap();

    // Should find SELECT (case insensitive)
    assert!(matches.iter().any(|p| p.replacement == "SELECT"));
}

#[test]
fn test_complete_dot_command_filtered() {
    let completer = create_test_completer();
    let history = rustyline::history::DefaultHistory::new();
    let ctx = rustyline::Context::new(&history);

    let (_, matches) = completer.complete(".he", 3, &ctx).unwrap();

    // Should find .help and .headers
    assert!(matches.iter().any(|p| p.replacement == ".help"));
    assert!(matches.iter().any(|p| p.replacement == ".headers"));

    // Should not find .quit
    assert!(!matches.iter().any(|p| p.replacement == ".quit"));
}

#[test]
fn test_complete_word_boundary() {
    let completer = create_test_completer();
    let history = rustyline::history::DefaultHistory::new();
    let ctx = rustyline::Context::new(&history);

    let (start, _) = completer.complete("SELECT id, ", 11, &ctx).unwrap();

    // Word should start at position 11 (after the space)
    assert_eq!(start, 11);
}

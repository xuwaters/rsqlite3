use std::path::PathBuf;

use super::*;

/// Helper to create a test CliState
fn create_test_state() -> CliState {
    let mut state = CliState::new(PathBuf::from(":memory:"));
    state.color_enabled = false;
    state
}

/// Helper to create an in-memory database
fn create_test_db() -> Connection {
    let conn = Connection::open_in_memory().expect("Failed to open in-memory DB");
    conn.execute(
        "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT, email TEXT)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO users (name, email) VALUES ('Alice', 'alice@example.com')",
        [],
    )
    .unwrap();
    conn
}

// ===================
// parse_bool_arg tests
// ===================

#[test]
fn test_parse_bool_arg_on() {
    assert_eq!(parse_bool_arg("on"), Some(true));
    assert_eq!(parse_bool_arg("ON"), Some(true));
    assert_eq!(parse_bool_arg("On"), Some(true));
}

#[test]
fn test_parse_bool_arg_off() {
    assert_eq!(parse_bool_arg("off"), Some(false));
    assert_eq!(parse_bool_arg("OFF"), Some(false));
    assert_eq!(parse_bool_arg("Off"), Some(false));
}

#[test]
fn test_parse_bool_arg_numeric() {
    assert_eq!(parse_bool_arg("1"), Some(true));
    assert_eq!(parse_bool_arg("0"), Some(false));
}

#[test]
fn test_parse_bool_arg_yes_no() {
    assert_eq!(parse_bool_arg("yes"), Some(true));
    assert_eq!(parse_bool_arg("no"), Some(false));
    assert_eq!(parse_bool_arg("YES"), Some(true));
    assert_eq!(parse_bool_arg("NO"), Some(false));
}

#[test]
fn test_parse_bool_arg_true_false() {
    assert_eq!(parse_bool_arg("true"), Some(true));
    assert_eq!(parse_bool_arg("false"), Some(false));
    assert_eq!(parse_bool_arg("TRUE"), Some(true));
    assert_eq!(parse_bool_arg("FALSE"), Some(false));
}

#[test]
fn test_parse_bool_arg_invalid() {
    assert_eq!(parse_bool_arg("invalid"), None);
    assert_eq!(parse_bool_arg("maybe"), None);
    assert_eq!(parse_bool_arg(""), None);
    assert_eq!(parse_bool_arg("2"), None);
}

// ===================
// parse_command tests
// ===================

#[test]
fn test_parse_command_simple() {
    let result = parse_command(".help");
    assert!(result.is_some());
    let (cmd, args) = result.unwrap();
    assert_eq!(cmd, ".help");
    assert!(args.is_empty());
}

#[test]
fn test_parse_command_with_arg() {
    let result = parse_command(".mode csv");
    assert!(result.is_some());
    let (cmd, args) = result.unwrap();
    assert_eq!(cmd, ".mode");
    assert_eq!(args, vec!["csv"]);
}

#[test]
fn test_parse_command_with_multiple_args() {
    let result = parse_command(".import file.csv table_name");
    assert!(result.is_some());
    let (cmd, args) = result.unwrap();
    assert_eq!(cmd, ".import");
    assert_eq!(args, vec!["file.csv", "table_name"]);
}

#[test]
fn test_parse_command_not_dot_command() {
    let result = parse_command("SELECT * FROM users");
    assert!(result.is_none());
}

#[test]
fn test_parse_command_empty() {
    let result = parse_command("");
    assert!(result.is_none());
}

#[test]
fn test_parse_command_whitespace() {
    let result = parse_command("   ");
    assert!(result.is_none());
}

// ===================
// cmd_mode tests
// ===================

#[test]
fn test_cmd_mode_set_csv() {
    let mut state = create_test_state();
    cmd_mode(&mut state, Some("csv")).unwrap();
    assert_eq!(state.output_mode, OutputMode::Csv);
}

#[test]
fn test_cmd_mode_set_json() {
    let mut state = create_test_state();
    cmd_mode(&mut state, Some("json")).unwrap();
    assert_eq!(state.output_mode, OutputMode::Json);
}

#[test]
fn test_cmd_mode_set_table() {
    let mut state = create_test_state();
    state.set_mode(OutputMode::List); // Change from default
    cmd_mode(&mut state, Some("table")).unwrap();
    assert_eq!(state.output_mode, OutputMode::Table);
}

#[test]
fn test_cmd_mode_invalid() {
    let mut state = create_test_state();
    let result = cmd_mode(&mut state, Some("invalid"));
    assert!(result.is_err());
}

// ===================
// cmd_headers tests
// ===================

#[test]
fn test_cmd_headers_on() {
    let mut state = create_test_state();
    state.set_headers(false);
    cmd_headers(&mut state, Some("on")).unwrap();
    assert!(state.show_headers);
}

#[test]
fn test_cmd_headers_off() {
    let mut state = create_test_state();
    cmd_headers(&mut state, Some("off")).unwrap();
    assert!(!state.show_headers);
}

#[test]
fn test_cmd_headers_yes() {
    let mut state = create_test_state();
    state.set_headers(false);
    cmd_headers(&mut state, Some("yes")).unwrap();
    assert!(state.show_headers);
}

#[test]
fn test_cmd_headers_numeric() {
    let mut state = create_test_state();
    cmd_headers(&mut state, Some("0")).unwrap();
    assert!(!state.show_headers);

    cmd_headers(&mut state, Some("1")).unwrap();
    assert!(state.show_headers);
}

#[test]
fn test_cmd_headers_invalid() {
    let mut state = create_test_state();
    let result = cmd_headers(&mut state, Some("maybe"));
    assert!(result.is_err());
}

// ===================
// cmd_separator tests
// ===================

#[test]
fn test_cmd_separator_set() {
    let mut state = create_test_state();
    cmd_separator(&mut state, Some("\t")).unwrap();
    assert_eq!(state.separator, "\t");
}

#[test]
fn test_cmd_separator_comma() {
    let mut state = create_test_state();
    cmd_separator(&mut state, Some(",")).unwrap();
    assert_eq!(state.separator, ",");
}

// ===================
// cmd_nullvalue tests
// ===================

#[test]
fn test_cmd_nullvalue_set() {
    let mut state = create_test_state();
    cmd_nullvalue(&mut state, Some("NULL")).unwrap();
    assert_eq!(state.null_value, "NULL");
}

#[test]
fn test_cmd_nullvalue_custom() {
    let mut state = create_test_state();
    cmd_nullvalue(&mut state, Some("(nil)")).unwrap();
    assert_eq!(state.null_value, "(nil)");
}

// ===================
// cmd_timer tests
// ===================

#[test]
fn test_cmd_timer_on() {
    let mut state = create_test_state();
    cmd_timer(&mut state, Some("on")).unwrap();
    assert!(state.timer);
}

#[test]
fn test_cmd_timer_off() {
    let mut state = create_test_state();
    state.set_timer(true);
    cmd_timer(&mut state, Some("off")).unwrap();
    assert!(!state.timer);
}

#[test]
fn test_cmd_timer_invalid() {
    let mut state = create_test_state();
    let result = cmd_timer(&mut state, Some("invalid"));
    assert!(result.is_err());
}

// ===================
// cmd_echo tests
// ===================

#[test]
fn test_cmd_echo_on() {
    let mut state = create_test_state();
    cmd_echo(&mut state, Some("on")).unwrap();
    assert!(state.echo);
}

#[test]
fn test_cmd_echo_off() {
    let mut state = create_test_state();
    state.set_echo(true);
    cmd_echo(&mut state, Some("off")).unwrap();
    assert!(!state.echo);
}

#[test]
fn test_cmd_echo_invalid() {
    let mut state = create_test_state();
    let result = cmd_echo(&mut state, Some("invalid"));
    assert!(result.is_err());
}

// ===================
// cmd_tables tests (with database)
// ===================

#[test]
fn test_cmd_tables_basic() {
    let conn = create_test_db();
    let mut state = create_test_state();

    // Redirect output to avoid printing
    let _ = state.set_output_file(Some("/dev/null".to_string()));

    let result = cmd_tables(&conn, &mut state, None);
    assert!(result.is_ok());
}

#[test]
fn test_cmd_tables_with_pattern() {
    let conn = create_test_db();
    conn.execute("CREATE TABLE orders (id INTEGER)", [])
        .unwrap();

    let mut state = create_test_state();
    let _ = state.set_output_file(Some("/dev/null".to_string()));

    // Pattern that matches 'users'
    let result = cmd_tables(&conn, &mut state, Some("user"));
    assert!(result.is_ok());
}

// ===================
// execute tests (command dispatch)
// ===================

#[test]
fn test_execute_unknown_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    let result = execute(&conn, ".unknown", &mut state);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Unknown command"));
}

#[test]
fn test_execute_empty_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    let result = execute(&conn, "", &mut state);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Empty command"));
}

#[test]
fn test_execute_mode_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    execute(&conn, ".mode csv", &mut state).unwrap();
    assert_eq!(state.output_mode, OutputMode::Csv);
}

#[test]
fn test_execute_headers_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    execute(&conn, ".headers off", &mut state).unwrap();
    assert!(!state.show_headers);
}

#[test]
fn test_execute_separator_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    execute(&conn, ".separator ,", &mut state).unwrap();
    assert_eq!(state.separator, ",");
}

#[test]
fn test_execute_nullvalue_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    execute(&conn, ".nullvalue NULL", &mut state).unwrap();
    assert_eq!(state.null_value, "NULL");
}

#[test]
fn test_execute_timer_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    execute(&conn, ".timer on", &mut state).unwrap();
    assert!(state.timer);
}

#[test]
fn test_execute_echo_command() {
    let conn = create_test_db();
    let mut state = create_test_state();

    execute(&conn, ".echo on", &mut state).unwrap();
    assert!(state.echo);
}

#[test]
fn test_execute_import_missing_args() {
    let conn = create_test_db();
    let mut state = create_test_state();

    let result = execute(&conn, ".import file.csv", &mut state);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Usage"));
}

#[test]
fn test_execute_read_missing_arg() {
    let conn = create_test_db();
    let mut state = create_test_state();

    let result = execute(&conn, ".read", &mut state);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Usage"));
}

// ===================
// cmd_width tests
// ===================

#[test]
fn test_cmd_width() {
    let mut state = create_test_state();
    let conn = create_test_db();

    // Test setting valid widths
    let result = execute(&conn, ".width 10 20 30", &mut state);
    assert!(result.is_ok());
    assert_eq!(state.column_widths, vec![10, 20, 30]);

    // Test zero width
    let result = execute(&conn, ".width 0 5", &mut state);
    assert!(result.is_ok());
    assert_eq!(state.column_widths, vec![0, 5]);

    // Test invalid width
    let result = execute(&conn, ".width abc", &mut state);
    assert!(result.is_err());

    // Test empty
    let result = execute(&conn, ".width", &mut state);
    assert!(result.is_err());
}

// ===================
// cmd_bail tests
// ===================

#[test]
fn test_cmd_bail() {
    let mut state = create_test_state();
    let conn = create_test_db();

    // Default is off
    assert!(!state.bail);

    // Turn on
    let result = execute(&conn, ".bail on", &mut state);
    assert!(result.is_ok());
    assert!(state.bail);

    // Turn off
    let result = execute(&conn, ".bail off", &mut state);
    assert!(result.is_ok());
    assert!(!state.bail);

    // Invalid
    let result = execute(&conn, ".bail invalid", &mut state);
    assert!(result.is_err());
}

// ===================
// cmd_open tests
// ===================

#[test]
fn test_cmd_open() {
    let conn = create_test_db();
    let mut state = create_test_state();

    let result = execute(&conn, ".open new_db.sqlite", &mut state).unwrap();
    match result {
        CommandResult::ChangeDb(path) => {
            assert_eq!(path, PathBuf::from("new_db.sqlite"));
        }
        _ => panic!("Expected ChangeDb result"),
    }
}

// ===================
// output auto mode switch tests
// ===================

#[test]
fn test_output_auto_mode_switch() {
    let mut state = create_test_state();
    // Default mode is Table
    assert_eq!(state.output_mode, OutputMode::Table);

    // Set output to .csv
    let csv_path = "test_output.csv";
    let msg = state.set_output_file(Some(csv_path.to_string())).unwrap();

    assert!(msg.is_some());
    assert!(msg.unwrap().contains("csv"));
    assert_eq!(state.output_mode, OutputMode::Csv);
    assert_eq!(state.saved_output_mode, Some(OutputMode::Table));

    // Cleanup
    std::fs::remove_file(csv_path).unwrap_or(());

    // Reset to stdout
    let _ = state.set_output_file(None).unwrap();
    assert_eq!(state.output_mode, OutputMode::Table); // Restored
    assert!(state.saved_output_mode.is_none());
}

// ===================
// cmd_schema tests
// ===================

#[test]
fn test_cmd_schema_all() {
    let conn = create_test_db();
    let mut state = create_test_state();
    // Redirect output to a buffer if possible, or just check Result
    let result = cmd_schema(&conn, &mut state, None);
    assert!(result.is_ok(), "cmd_schema failed: {:?}", result.err());
}

#[test]
fn test_cmd_schema_table() {
    let conn = create_test_db();
    let mut state = create_test_state();
    let result = cmd_schema(&conn, &mut state, Some("users"));
    assert!(
        result.is_ok(),
        "cmd_schema for table failed: {:?}",
        result.err()
    );
}

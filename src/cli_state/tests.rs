use super::*;

// ===================
// OutputMode tests
// ===================

#[test]
fn test_output_mode_from_str_list() {
    assert_eq!(OutputMode::from_str("list"), Some(OutputMode::List));
    assert_eq!(OutputMode::from_str("LIST"), Some(OutputMode::List));
}

#[test]
fn test_output_mode_from_str_csv() {
    assert_eq!(OutputMode::from_str("csv"), Some(OutputMode::Csv));
    assert_eq!(OutputMode::from_str("CSV"), Some(OutputMode::Csv));
}

#[test]
fn test_output_mode_from_str_column() {
    assert_eq!(OutputMode::from_str("column"), Some(OutputMode::Column));
    assert_eq!(OutputMode::from_str("columns"), Some(OutputMode::Column));
}

#[test]
fn test_output_mode_from_str_line() {
    assert_eq!(OutputMode::from_str("line"), Some(OutputMode::Line));
}

#[test]
fn test_output_mode_from_str_json() {
    assert_eq!(OutputMode::from_str("json"), Some(OutputMode::Json));
}

#[test]
fn test_output_mode_from_str_table() {
    assert_eq!(OutputMode::from_str("table"), Some(OutputMode::Table));
    assert_eq!(OutputMode::from_str("box"), Some(OutputMode::Table));
}

#[test]
fn test_output_mode_from_str_markdown() {
    assert_eq!(OutputMode::from_str("markdown"), Some(OutputMode::Markdown));
    assert_eq!(OutputMode::from_str("md"), Some(OutputMode::Markdown));
}

#[test]
fn test_output_mode_from_str_invalid() {
    assert_eq!(OutputMode::from_str("invalid"), None);
    assert_eq!(OutputMode::from_str(""), None);
}

#[test]
fn test_output_mode_as_str() {
    assert_eq!(OutputMode::List.as_str(), "list");
    assert_eq!(OutputMode::Csv.as_str(), "csv");
    assert_eq!(OutputMode::Column.as_str(), "column");
    assert_eq!(OutputMode::Line.as_str(), "line");
    assert_eq!(OutputMode::Json.as_str(), "json");
    assert_eq!(OutputMode::Table.as_str(), "table");
    assert_eq!(OutputMode::Markdown.as_str(), "markdown");
}

// ===================
// CliState tests
// ===================

#[test]
fn test_cli_state_new_defaults() {
    let state = CliState::new(PathBuf::from(":memory:"));

    assert_eq!(state.output_mode, OutputMode::Table);
    assert!(state.show_headers);
    assert_eq!(state.separator, "|");
    assert_eq!(state.null_value, "");
    assert!(!state.echo);
    assert!(!state.bail);
    assert!(!state.timer);
    assert!(state.output_file.is_none());
}

#[test]
fn test_cli_state_set_mode() {
    let mut state = CliState::new(PathBuf::from(":memory:"));

    state.set_mode(OutputMode::Csv);
    assert_eq!(state.output_mode, OutputMode::Csv);

    state.set_mode(OutputMode::Json);
    assert_eq!(state.output_mode, OutputMode::Json);
}

#[test]
fn test_cli_state_set_headers() {
    let mut state = CliState::new(PathBuf::from(":memory:"));
    assert!(state.show_headers);

    state.set_headers(false);
    assert!(!state.show_headers);

    state.set_headers(true);
    assert!(state.show_headers);
}

#[test]
fn test_cli_state_set_separator() {
    let mut state = CliState::new(PathBuf::from(":memory:"));

    state.set_separator("\t".to_string());
    assert_eq!(state.separator, "\t");

    state.set_separator(",".to_string());
    assert_eq!(state.separator, ",");
}

#[test]
fn test_cli_state_set_null_value() {
    let mut state = CliState::new(PathBuf::from(":memory:"));

    state.set_null_value("NULL".to_string());
    assert_eq!(state.null_value, "NULL");

    state.set_null_value("(nil)".to_string());
    assert_eq!(state.null_value, "(nil)");
}

#[test]
fn test_cli_state_set_echo() {
    let mut state = CliState::new(PathBuf::from(":memory:"));
    assert!(!state.echo);

    state.set_echo(true);
    assert!(state.echo);

    state.set_echo(false);
    assert!(!state.echo);
}

#[test]
fn test_cli_state_set_bail() {
    let mut state = CliState::new(PathBuf::from(":memory:"));
    assert!(!state.bail);

    state.set_bail(true);
    assert!(state.bail);

    state.set_bail(false);
    assert!(!state.bail);
}

#[test]
fn test_cli_state_set_timer() {
    let mut state = CliState::new(PathBuf::from(":memory:"));
    assert!(!state.timer);

    state.set_timer(true);
    assert!(state.timer);

    state.set_timer(false);
    assert!(!state.timer);
}

#[test]
fn test_cli_state_get_settings() {
    let state = CliState::new(PathBuf::from("/path/to/test.db"));
    let settings = state.get_settings();

    assert!(settings.contains("echo: off"));
    assert!(settings.contains("headers: on"));
    assert!(settings.contains("mode: table"));
    assert!(settings.contains("output: stdout"));
    assert!(settings.contains("/path/to/test.db"));
}

#[test]
fn test_cli_state_get_settings_modified() {
    let mut state = CliState::new(PathBuf::from(":memory:"));
    state.set_mode(OutputMode::Csv);
    state.set_headers(false);
    state.set_echo(true);
    state.set_null_value("N/A".to_string());
    state.set_separator(",".to_string());

    let settings = state.get_settings();

    assert!(settings.contains("echo: on"));
    assert!(settings.contains("headers: off"));
    assert!(settings.contains("mode: csv"));
    assert!(settings.contains("nullvalue: \"N/A\""));
    assert!(settings.contains("colseparator: \",\""));
}

#[test]
fn test_cli_state_set_output_file_and_back() {
    use std::fs;
    let mut state = CliState::new(PathBuf::from(":memory:"));

    // Create a temp file
    let temp_path = "/tmp/test_cli_state_output.txt";
    state.set_output_file(Some(temp_path.to_string())).unwrap();
    assert!(state.output_file.is_some());

    // Reset to stdout
    state.set_output_file(None).unwrap();
    assert!(state.output_file.is_none());

    // Cleanup
    let _ = fs::remove_file(temp_path);
}

#[test]
fn test_cli_state_database_path() {
    let path = PathBuf::from("/path/to/database.db");
    let state = CliState::new(path.clone());

    assert_eq!(state.database_path, path);
}

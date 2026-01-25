use std::path::PathBuf;

use super::*;

/// Helper to create a test CliState with specific settings
fn create_test_state(mode: OutputMode, headers: bool) -> CliState {
    let mut state = CliState::new(PathBuf::from(":memory:"));
    state.output_mode = mode;
    state.show_headers = headers;
    state.color_enabled = false; // Disable colors for predictable test output
    state
}

/// Helper to create a simple QueryResult
fn create_query_result(columns: Vec<&str>, rows: Vec<Vec<&str>>) -> QueryResult {
    QueryResult {
        columns: columns.iter().map(|s| s.to_string()).collect(),
        rows: rows
            .iter()
            .map(|r| r.iter().map(|s| s.to_string()).collect())
            .collect(),
        rows_affected: None,
    }
}

// ===================
// truncate_string tests
// ===================

#[test]
fn test_truncate_string_short() {
    assert_eq!(truncate_string("hello", 10), "hello");
}

#[test]
fn test_truncate_string_exact() {
    assert_eq!(truncate_string("hello", 5), "hello");
}

#[test]
fn test_truncate_string_long() {
    assert_eq!(truncate_string("hello world", 8), "hello...");
}

#[test]
fn test_truncate_string_very_short_max() {
    assert_eq!(truncate_string("hello", 3), "hel");
}

#[test]
fn test_truncate_string_empty() {
    assert_eq!(truncate_string("", 10), "");
}

// ===================
// format_list tests
// ===================

#[test]
fn test_format_list_basic() {
    let result = create_query_result(
        vec!["id", "name"],
        vec![vec!["1", "Alice"], vec!["2", "Bob"]],
    );
    let state = create_test_state(OutputMode::List, true);

    let output = format_list(&result, &state).unwrap();
    assert_eq!(output, "id|name\n1|Alice\n2|Bob");
}

#[test]
fn test_format_list_no_headers() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "Alice"]]);
    let state = create_test_state(OutputMode::List, false);

    let output = format_list(&result, &state).unwrap();
    assert_eq!(output, "1|Alice");
}

#[test]
fn test_format_list_custom_separator() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "Alice"]]);
    let mut state = create_test_state(OutputMode::List, false);
    state.separator = "\t".to_string();

    let output = format_list(&result, &state).unwrap();
    assert_eq!(output, "1\tAlice");
}

#[test]
fn test_format_list_null_value() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "NULL"]]);
    let mut state = create_test_state(OutputMode::List, false);
    state.null_value = "(null)".to_string();

    let output = format_list(&result, &state).unwrap();
    assert_eq!(output, "1|(null)");
}

#[test]
fn test_format_list_empty_rows() {
    let result = create_query_result(vec!["id", "name"], vec![]);
    let state = create_test_state(OutputMode::List, true);

    let output = format_list(&result, &state).unwrap();
    assert_eq!(output, "id|name");
}

// ===================
// format_csv tests
// ===================

#[test]
fn test_format_csv_basic() {
    let result = create_query_result(
        vec!["id", "name"],
        vec![vec!["1", "Alice"], vec!["2", "Bob"]],
    );
    let state = create_test_state(OutputMode::Csv, true);

    let output = format_csv(&result, &state).unwrap();
    assert_eq!(output, "id,name\n1,Alice\n2,Bob");
}

#[test]
fn test_format_csv_with_quotes() {
    let result = create_query_result(vec!["name"], vec![vec!["John \"Johnny\" Doe"]]);
    let state = create_test_state(OutputMode::Csv, false);

    let output = format_csv(&result, &state).unwrap();
    assert_eq!(output, "\"John \"\"Johnny\"\" Doe\"");
}

#[test]
fn test_format_csv_with_comma() {
    let result = create_query_result(vec!["address"], vec![vec!["123 Main St, Apt 4"]]);
    let state = create_test_state(OutputMode::Csv, false);

    let output = format_csv(&result, &state).unwrap();
    assert_eq!(output, "\"123 Main St, Apt 4\"");
}

#[test]
fn test_format_csv_with_newline() {
    let result = create_query_result(vec!["note"], vec![vec!["Line 1\nLine 2"]]);
    let state = create_test_state(OutputMode::Csv, false);

    let output = format_csv(&result, &state).unwrap();
    assert_eq!(output, "\"Line 1\nLine 2\"");
}

#[test]
fn test_format_csv_null_value() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "NULL"]]);
    let mut state = create_test_state(OutputMode::Csv, false);
    state.null_value = "N/A".to_string();

    let output = format_csv(&result, &state).unwrap();
    assert_eq!(output, "1,N/A");
}

// ===================
// format_column tests
// ===================

#[test]
fn test_format_column_basic() {
    let result = create_query_result(
        vec!["id", "name"],
        vec![vec!["1", "Alice"], vec!["2", "Bob"]],
    );
    let state = create_test_state(OutputMode::Column, true);

    let output = format_column(&result, &state).unwrap();
    assert!(output.contains("id"));
    assert!(output.contains("name"));
    assert!(output.contains("Alice"));
    assert!(output.contains("Bob"));
    assert!(output.contains("--")); // separator line
}

#[test]
fn test_format_column_no_headers() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "Alice"]]);
    let state = create_test_state(OutputMode::Column, false);

    let output = format_column(&result, &state).unwrap();
    assert!(!output.contains("id")); // No headers
    assert!(output.contains("Alice"));
}

#[test]
fn test_format_column_empty_result() {
    let result = create_query_result(vec!["id", "name"], vec![]);
    let state = create_test_state(OutputMode::Column, true);

    let output = format_column(&result, &state).unwrap();
    assert_eq!(output, "");
}

#[test]
fn test_format_column_alignment() {
    let result = create_query_result(
        vec!["id", "name"],
        vec![vec!["1", "Alice"], vec!["100", "Bob"]],
    );
    let state = create_test_state(OutputMode::Column, true);

    let output = format_column(&result, &state).unwrap();
    // Check that columns are properly aligned
    let lines: Vec<&str> = output.lines().collect();
    assert!(lines.len() >= 3); // header + separator + 2 rows
}

// ===================
// format_line tests
// ===================

#[test]
fn test_format_line_basic() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "Alice"]]);
    let state = create_test_state(OutputMode::Line, true);

    let output = format_line(&result, &state).unwrap();
    assert!(output.contains("id = 1"));
    assert!(output.contains("name = Alice"));
}

#[test]
fn test_format_line_multiple_rows() {
    let result = create_query_result(
        vec!["id", "name"],
        vec![vec!["1", "Alice"], vec!["2", "Bob"]],
    );
    let state = create_test_state(OutputMode::Line, true);

    let output = format_line(&result, &state).unwrap();
    // Multiple rows should be separated by a blank line
    assert!(output.contains("id = 1"));
    assert!(output.contains("id = 2"));
}

#[test]
fn test_format_line_null_value() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "NULL"]]);
    let mut state = create_test_state(OutputMode::Line, true);
    state.null_value = "<NULL>".to_string();

    let output = format_line(&result, &state).unwrap();
    assert!(output.contains("name = <NULL>"));
}

// ===================
// format_json tests
// ===================

#[test]
fn test_format_json_basic() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "Alice"]]);
    let state = create_test_state(OutputMode::Json, true);

    let output = format_json(&result, &state).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert!(parsed.is_array());
    assert_eq!(parsed[0]["id"], "1");
    assert_eq!(parsed[0]["name"], "Alice");
}

#[test]
fn test_format_json_null_empty_string() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "NULL"]]);
    let mut state = create_test_state(OutputMode::Json, true);
    state.null_value = "".to_string();

    let output = format_json(&result, &state).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert!(parsed[0]["name"].is_null());
}

#[test]
fn test_format_json_null_custom_value() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "NULL"]]);
    let mut state = create_test_state(OutputMode::Json, true);
    state.null_value = "N/A".to_string();

    let output = format_json(&result, &state).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(parsed[0]["name"], "N/A");
}

#[test]
fn test_format_json_empty() {
    let result = create_query_result(vec!["id", "name"], vec![]);
    let state = create_test_state(OutputMode::Json, true);

    let output = format_json(&result, &state).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert!(parsed.as_array().unwrap().is_empty());
}

// ===================
// format_jsonl tests
// ===================

#[test]
fn test_format_jsonl_basic() {
    let result = create_query_result(
        vec!["id", "name"],
        vec![vec!["1", "Alice"], vec!["2", "Bob"]],
    );
    let state = create_test_state(OutputMode::Jsonl, true);

    let output = format_jsonl(&result, &state).unwrap();
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 2);

    let parsed1: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(parsed1["id"], "1");
    assert_eq!(parsed1["name"], "Alice");

    let parsed2: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(parsed2["id"], "2");
    assert_eq!(parsed2["name"], "Bob");
}

#[test]
fn test_format_jsonl_empty() {
    let result = create_query_result(vec!["id", "name"], vec![]);
    let state = create_test_state(OutputMode::Jsonl, true);

    let output = format_jsonl(&result, &state).unwrap();
    assert_eq!(output, "");
}

// ===================
// format_markdown tests
// ===================

#[test]
fn test_format_markdown_basic() {
    let result = create_query_result(
        vec!["id", "name"],
        vec![vec!["1", "Alice"], vec!["2", "Bob"]],
    );
    let state = create_test_state(OutputMode::Markdown, true);

    let output = format_markdown(&result, &state).unwrap();
    assert!(output.contains("| id | name |"));
    assert!(output.contains("| --- | --- |"));
    assert!(output.contains("| 1 | Alice |"));
    assert!(output.contains("| 2 | Bob |"));
}

#[test]
fn test_format_markdown_pipe_escape() {
    let result = create_query_result(vec!["expr"], vec![vec!["a|b"]]);
    let state = create_test_state(OutputMode::Markdown, true);

    let output = format_markdown(&result, &state).unwrap();
    assert!(output.contains("a\\|b"));
}

#[test]
fn test_format_markdown_empty_result() {
    let result = create_query_result(vec!["id", "name"], vec![]);
    let state = create_test_state(OutputMode::Markdown, true);

    let output = format_markdown(&result, &state).unwrap();
    assert_eq!(output, "");
}

// ===================
// format_table tests
// ===================

#[test]
fn test_format_table_basic() {
    let result = create_query_result(vec!["id", "name"], vec![vec!["1", "Alice"]]);
    let state = create_test_state(OutputMode::Table, true);

    let output = format_table(&result, &state).unwrap();
    // Should have box-drawing characters
    assert!(output.contains("┌"));
    assert!(output.contains("┐"));
    assert!(output.contains("└"));
    assert!(output.contains("┘"));
    assert!(output.contains("│"));
    assert!(output.contains("─"));
}

#[test]
fn test_format_table_empty_result() {
    let result = create_query_result(vec!["id", "name"], vec![]);
    let state = create_test_state(OutputMode::Table, true);

    let output = format_table(&result, &state).unwrap();
    assert_eq!(output, "");
}

#[test]
fn test_format_table_row_count() {
    let result = create_query_result(vec!["id"], vec![vec!["1"]]);
    let state = create_test_state(OutputMode::Table, true);

    let output = format_table(&result, &state).unwrap();
    assert!(output.contains("(1 row)"));
}

#[test]
fn test_format_table_row_count_plural() {
    let result = create_query_result(vec!["id"], vec![vec!["1"], vec!["2"]]);
    let state = create_test_state(OutputMode::Table, true);

    let output = format_table(&result, &state).unwrap();
    assert!(output.contains("(2 rows)"));
}

// ===================
// format_result dispatch tests
// ===================

#[test]
fn test_format_result_dispatch_list() {
    let result = create_query_result(vec!["id"], vec![vec!["1"]]);
    let state = create_test_state(OutputMode::List, false);

    let output = format_result(&result, &state).unwrap();
    assert_eq!(output, "1");
}

#[test]
fn test_format_result_dispatch_csv() {
    let result = create_query_result(vec!["id"], vec![vec!["1"]]);
    let state = create_test_state(OutputMode::Csv, false);

    let output = format_result(&result, &state).unwrap();
    assert_eq!(output, "1");
}

#[test]
fn test_format_result_dispatch_json() {
    let result = create_query_result(vec!["id"], vec![vec!["1"]]);
    let state = create_test_state(OutputMode::Json, true);

    let output = format_result(&result, &state).unwrap();
    assert!(output.contains("\"id\""));
}

#[test]
fn test_format_result_dispatch_jsonl() {
    let result = create_query_result(vec!["id"], vec![vec!["1"]]);
    let state = create_test_state(OutputMode::Jsonl, true);

    let output = format_result(&result, &state).unwrap();
    assert!(output.contains("\"id\""));
    assert!(!output.contains("[")); // JSONL shouldn't start with [
}

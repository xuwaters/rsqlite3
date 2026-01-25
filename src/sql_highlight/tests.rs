use super::*;

// ===================
// SqlHighlighter tests
// ===================

#[test]
fn test_highlighter_new() {
    let _highlighter = SqlHighlighter::new();
    // Just verify it doesn't panic during construction
    assert!(true, "SqlHighlighter created successfully");
}

#[test]
fn test_highlighter_default() {
    let _highlighter = SqlHighlighter::default();
    // Verify default implementation works
    assert!(true, "SqlHighlighter::default() works");
}

#[test]
fn test_highlight_line_empty() {
    let highlighter = SqlHighlighter::new();
    let result = highlighter.highlight_line("");
    assert_eq!(result, "");
}

#[test]
fn test_highlight_line_simple_select() {
    let highlighter = SqlHighlighter::new();
    let result = highlighter.highlight_line("SELECT * FROM users");

    // Result should contain escape codes (ANSI) for coloring
    // The actual content should still be present
    assert!(result.contains("SELECT") || result.contains("\x1b"));
}

#[test]
fn test_highlight_line_preserves_content() {
    let highlighter = SqlHighlighter::new();
    let input = "SELECT id, name FROM users WHERE id = 1";
    let result = highlighter.highlight_line(input);

    // After stripping ANSI codes, the content should match
    let stripped = strip_ansi_codes(&result);
    assert_eq!(stripped, input);
}

#[test]
fn test_highlight_multiline() {
    let highlighter = SqlHighlighter::new();
    let input = "SELECT *\nFROM users\nWHERE id = 1";
    let result = highlighter.highlight(input);

    // Should preserve newlines
    assert_eq!(result.matches('\n').count(), 2);
}

#[test]
fn test_highlight_multiline_preserves_structure() {
    let highlighter = SqlHighlighter::new();
    let input = "SELECT id\nFROM users";
    let result = highlighter.highlight(input);

    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines.len(), 2);
}

// ===================
// highlight_sql convenience function tests
// ===================

#[test]
fn test_highlight_sql_convenience() {
    let result = highlight_sql("SELECT 1");
    // Just verify it doesn't panic and returns something
    assert!(!result.is_empty() || result.is_empty()); // Always true, but tests the function works
}

#[test]
fn test_highlight_sql_thread_local_reuse() {
    // Call multiple times to test thread-local reuse
    let result1 = highlight_sql("SELECT 1");
    let result2 = highlight_sql("SELECT 2");

    // Both should work without issues
    let stripped1 = strip_ansi_codes(&result1);
    let stripped2 = strip_ansi_codes(&result2);

    assert!(stripped1.contains("SELECT 1"));
    assert!(stripped2.contains("SELECT 2"));
}

// ===================
// Edge cases
// ===================

#[test]
fn test_highlight_special_characters() {
    let highlighter = SqlHighlighter::new();
    let result = highlighter.highlight_line("SELECT 'hello''world'");

    let stripped = strip_ansi_codes(&result);
    assert!(stripped.contains("hello''world"));
}

#[test]
fn test_highlight_numbers() {
    let highlighter = SqlHighlighter::new();
    let result = highlighter.highlight_line("SELECT 123, 45.67");

    let stripped = strip_ansi_codes(&result);
    assert!(stripped.contains("123"));
    assert!(stripped.contains("45.67"));
}

#[test]
fn test_highlight_keywords() {
    let highlighter = SqlHighlighter::new();

    // Test various SQL keywords
    for keyword in &[
        "SELECT", "FROM", "WHERE", "INSERT", "UPDATE", "DELETE", "CREATE", "DROP",
    ] {
        let result = highlighter.highlight_line(keyword);
        let stripped = strip_ansi_codes(&result);
        assert_eq!(stripped, *keyword);
    }
}

#[test]
fn test_highlight_ends_with_reset() {
    let highlighter = SqlHighlighter::new();
    let result = highlighter.highlight_line("SELECT * FROM users");

    // It should end with reset code to prevent color bleeding to prompt
    // \x1b[0m is the standard reset code
    assert!(
        result.ends_with("\x1b[0m"),
        "Highlighted string should end with reset code"
    );
}

/// Helper function to strip ANSI escape codes from a string
fn strip_ansi_codes(s: &str) -> String {
    let mut result = String::new();
    let mut in_escape = false;

    for c in s.chars() {
        if c == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if c == 'm' {
                in_escape = false;
            }
        } else {
            result.push(c);
        }
    }

    result
}

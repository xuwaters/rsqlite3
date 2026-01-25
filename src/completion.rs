use rusqlite::Connection;
use rustyline::completion::{Completer, Pair};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Context, Helper};
use rustyline::Result as RustylineResult;

pub struct SqlCompleter {
    db_path: String,
    cached_tables: Vec<String>,
    cached_columns: Vec<(String, String)>, // (table, column)
}

impl Helper for SqlCompleter {}
impl Hinter for SqlCompleter {
    type Hint = String;
}
impl Validator for SqlCompleter {}
impl Highlighter for SqlCompleter {}

impl SqlCompleter {
    pub fn new(db_path: String) -> Self {
        Self {
            db_path,
            cached_tables: Vec::new(),
            cached_columns: Vec::new(),
        }
    }

    /// Refresh table and column cache from database
    pub fn refresh_cache(&mut self) -> rusqlite::Result<()> {
        if let Ok(conn) = Connection::open(&self.db_path) {
            // Get all tables
            self.cached_tables = crate::db::get_tables(&conn)?;

            // Get all columns for each table
            self.cached_columns.clear();
            for table in &self.cached_tables {
                if let Ok(schema) = crate::db::get_schema(&conn, table) {
                    for col in schema.columns {
                        self.cached_columns.push((table.clone(), col.name));
                    }
                }
            }
        }
        Ok(())
    }

    /// Get SQL keywords
    fn get_sql_keywords() -> Vec<&'static str> {
        vec![
            "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET",
            "DELETE", "CREATE", "TABLE", "DROP", "ALTER", "INDEX", "ON", "PRIMARY",
            "KEY", "FOREIGN", "REFERENCES", "UNIQUE", "NOT", "NULL", "DEFAULT",
            "CHECK", "AS", "JOIN", "INNER", "LEFT", "RIGHT", "OUTER", "CROSS",
            "GROUP", "BY", "HAVING", "ORDER", "LIMIT", "OFFSET", "UNION", "ALL",
            "DISTINCT", "AND", "OR", "IN", "BETWEEN", "LIKE", "GLOB", "CASE",
            "WHEN", "THEN", "ELSE", "END", "EXISTS", "COUNT", "SUM", "AVG",
            "MIN", "MAX", "CAST", "COALESCE", "NULLIF", "IFNULL", "LENGTH",
            "SUBSTR", "UPPER", "LOWER", "TRIM", "REPLACE", "ROUND", "ABS",
            "DATETIME", "DATE", "TIME", "STRFTIME", "PRAGMA", "BEGIN", "COMMIT",
            "ROLLBACK", "TRANSACTION", "SAVEPOINT", "RELEASE", "ATTACH", "DETACH",
            "DATABASE", "TEMPORARY", "TEMP", "VIEW", "TRIGGER", "IF", "AUTOINCREMENT",
        ]
    }

    /// Get dot commands
    fn get_dot_commands() -> Vec<&'static str> {
        vec![
            ".help", ".quit", ".exit", ".tables", ".schema", ".mode", ".headers",
            ".show", ".dump", ".import", ".output", ".read", ".databases",
            ".separator", ".nullvalue", ".timer", ".echo", ".bail",
        ]
    }

    /// Get output mode names
    fn get_output_modes() -> Vec<&'static str> {
        vec!["list", "csv", "column", "json", "line", "table", "markdown"]
    }

    /// Get on/off options
    fn get_on_off() -> Vec<&'static str> {
        vec!["on", "off"]
    }

    /// Detect context and provide appropriate completions
    fn get_context_completions(&self, line: &str, pos: usize) -> Vec<String> {
        let before_cursor = &line[..pos];
        let words: Vec<&str> = before_cursor.split_whitespace().collect();

        if words.is_empty() {
            return Vec::new();
        }

        let _last_word = words.last().unwrap_or(&"");

        // If line starts with dot, handle dot command completions
        if before_cursor.trim_start().starts_with('.') {
            // Check if we have a complete dot command (with or without arguments)
            if words.len() >= 1 {
                let dot_cmd = words[0].to_lowercase();

                // Check if there's a space after the dot command (indicating we want to complete an argument)
                // or if we already have started typing an argument (words.len() >= 2)
                let has_space_after_cmd = before_cursor.ends_with(' ') || words.len() >= 2;

                if has_space_after_cmd {
                    // .schema [TABLE] - suggest table names
                    if dot_cmd == ".schema" {
                        return self.cached_tables.iter().cloned().collect();
                    }

                    // .dump [TABLE] - suggest table names
                    if dot_cmd == ".dump" {
                        return self.cached_tables.iter().cloned().collect();
                    }

                    // .mode [MODE] - suggest output modes
                    if dot_cmd == ".mode" {
                        return Self::get_output_modes()
                            .iter()
                            .map(|s| s.to_string())
                            .collect();
                    }

                    // .headers on|off - suggest on/off
                    if dot_cmd == ".headers" {
                        return Self::get_on_off()
                            .iter()
                            .map(|s| s.to_string())
                            .collect();
                    }

                    // .timer on|off - suggest on/off
                    if dot_cmd == ".timer" {
                        return Self::get_on_off()
                            .iter()
                            .map(|s| s.to_string())
                            .collect();
                    }

                    // .echo on|off - suggest on/off
                    if dot_cmd == ".echo" {
                        return Self::get_on_off()
                            .iter()
                            .map(|s| s.to_string())
                            .collect();
                    }

                    // .import FILE TABLE - suggest table names on second argument
                    if dot_cmd == ".import" && words.len() >= 3 {
                        return self.cached_tables.iter().cloned().collect();
                    }
                }
            }

            // Otherwise, suggest dot commands themselves
            return Self::get_dot_commands()
                .iter()
                .map(|s| s.to_string())
                .collect();
        }

        // Detect context based on previous words
        let mut completions = Vec::new();

        // After FROM, JOIN, UPDATE, INTO, TABLE - suggest table names
        if words.len() >= 2 {
            let prev_word = words[words.len() - 2].to_uppercase();
            if prev_word == "FROM" || prev_word == "JOIN" || prev_word == "UPDATE"
                || prev_word == "INTO" || prev_word == "TABLE" {
                completions.extend(self.cached_tables.iter().cloned());
                return completions;
            }
        }

        // After SELECT, WHERE - suggest column names or keywords
        if words.len() >= 2 {
            let prev_word = words[words.len() - 2].to_uppercase();
            if prev_word == "SELECT" || prev_word == "WHERE" || prev_word == "SET" {
                // Add column names from all tables
                for (_, col) in &self.cached_columns {
                    if !completions.contains(col) {
                        completions.push(col.clone());
                    }
                }

                // Also add some common keywords
                completions.extend(vec![
                    "COUNT".to_string(),
                    "SUM".to_string(),
                    "AVG".to_string(),
                    "MAX".to_string(),
                    "MIN".to_string(),
                ]);
                return completions;
            }
        }

        // Default: suggest SQL keywords and table names
        completions.extend(
            Self::get_sql_keywords()
                .iter()
                .map(|s| s.to_string())
        );
        completions.extend(self.cached_tables.iter().cloned());

        completions
    }
}

impl Completer for SqlCompleter {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> RustylineResult<(usize, Vec<Pair>)> {
        // Get the word being completed
        let mut start = pos;
        while start > 0 {
            let ch = line.chars().nth(start - 1);
            if let Some(c) = ch {
                if c.is_alphanumeric() || c == '_' || c == '.' {
                    start -= 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        let word = &line[start..pos];
        let word_lower = word.to_lowercase();

        // Get context-appropriate completions
        let candidates = self.get_context_completions(line, pos);

        // Filter candidates that match the current word
        let matches: Vec<Pair> = candidates
            .into_iter()
            .filter(|candidate| {
                candidate.to_lowercase().starts_with(&word_lower)
            })
            .map(|candidate| Pair {
                display: candidate.clone(),
                replacement: candidate,
            })
            .collect();

        Ok((start, matches))
    }
}

/// Helper for syntax highlighting (basic version)
pub fn highlight_sql(sql: &str, color_enabled: bool) -> String {
    if !color_enabled {
        return sql.to_string();
    }

    use nu_ansi_term::Color;

    let mut result = String::new();
    let mut current_word = String::new();
    let mut in_string = false;
    let mut string_char = ' ';

    let keywords: Vec<&str> = vec![
        "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET",
        "DELETE", "CREATE", "TABLE", "DROP", "ALTER", "INDEX", "JOIN", "INNER",
        "LEFT", "RIGHT", "OUTER", "ON", "GROUP", "BY", "ORDER", "LIMIT", "AND",
        "OR", "NOT", "NULL", "PRIMARY", "KEY", "FOREIGN", "REFERENCES", "UNIQUE",
    ];

    for ch in sql.chars() {
        if in_string {
            result.push(ch);
            if ch == string_char {
                in_string = false;
            }
        } else if ch == '\'' || ch == '"' {
            if !current_word.is_empty() {
                result.push_str(&current_word);
                current_word.clear();
            }
            result.push_str(&Color::Green.paint(ch.to_string()).to_string());
            in_string = true;
            string_char = ch;
        } else if ch.is_alphanumeric() || ch == '_' {
            current_word.push(ch);
        } else {
            if !current_word.is_empty() {
                let word_upper = current_word.to_uppercase();
                if keywords.contains(&word_upper.as_str()) {
                    result.push_str(&Color::Blue.bold().paint(&current_word).to_string());
                } else {
                    result.push_str(&current_word);
                }
                current_word.clear();
            }
            result.push(ch);
        }
    }

    if !current_word.is_empty() {
        let word_upper = current_word.to_uppercase();
        if keywords.contains(&word_upper.as_str()) {
            result.push_str(&Color::Blue.bold().paint(&current_word).to_string());
        } else {
            result.push_str(&current_word);
        }
    }

    result
}

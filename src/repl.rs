use rusqlite::Connection;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use std::path::PathBuf;
use anyhow::{Context, Result};

use crate::cli_state::CliState;
use crate::dot_commands;
use crate::sql_executor;

pub struct Repl {
    conn: Connection,
    pub state: CliState,
    editor: DefaultEditor,
    sql_buffer: String,
}

impl Repl {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let conn = Connection::open(&db_path)
            .with_context(|| format!("Failed to open database: {}", db_path.display()))?;

        let state = CliState::new(db_path.clone());
        let editor = DefaultEditor::new()?;

        Ok(Self {
            conn,
            state,
            editor,
            sql_buffer: String::new(),
        })
    }

    pub fn run(&mut self) -> Result<()> {
        // Print welcome message
        self.print_welcome();

        loop {
            // Determine prompt based on whether we're in a multi-line statement
            let prompt = if self.sql_buffer.is_empty() {
                "sqlite> "
            } else {
                "   ...> "
            };

            // Read a line
            let readline = self.editor.readline(prompt);

            match readline {
                Ok(line) => {
                    // Add to history
                    let _ = self.editor.add_history_entry(&line);

                    // Process the line
                    if let Err(e) = self.process_line(&line) {
                        eprintln!("Error: {}", e);

                        // Clear buffer on error if bail mode is off
                        if self.state.bail {
                            return Err(e);
                        }
                        self.sql_buffer.clear();
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    // Ctrl-C: Clear current buffer
                    self.sql_buffer.clear();
                    println!("^C");
                }
                Err(ReadlineError::Eof) => {
                    // Ctrl-D: Exit
                    break;
                }
                Err(err) => {
                    eprintln!("Error: {}", err);
                    break;
                }
            }
        }

        Ok(())
    }

    fn process_line(&mut self, line: &str) -> Result<()> {
        let trimmed = line.trim();

        // Check if it's a dot command
        if trimmed.starts_with('.') && self.sql_buffer.is_empty() {
            return self.process_dot_command(trimmed);
        }

        // Add to SQL buffer
        if !self.sql_buffer.is_empty() {
            self.sql_buffer.push(' ');
        }
        self.sql_buffer.push_str(line);

        // Check if the statement is complete (ends with semicolon)
        if self.is_complete_statement(&self.sql_buffer) {
            let sql = self.sql_buffer.trim().to_string();
            self.sql_buffer.clear();

            // Echo if enabled
            if self.state.echo {
                println!("{}", sql);
            }

            // Execute the SQL
            sql_executor::execute(&self.conn, &sql, &mut self.state)?;
        }

        Ok(())
    }

    fn process_dot_command(&mut self, command: &str) -> Result<()> {
        dot_commands::execute(&self.conn, command, &mut self.state)
    }

    fn is_complete_statement(&self, sql: &str) -> bool {
        let trimmed = sql.trim();

        // Simple check: ends with semicolon
        // TODO: More sophisticated parsing to handle semicolons in strings/comments
        trimmed.ends_with(';')
    }

    fn print_welcome(&self) {
        println!("rsqlite3 version 0.1.0");
        println!("Enter \".help\" for usage hints.");
        println!("Connected to {}", self.state.database_path.display());
    }
}

/// Run the REPL with the given database path
pub fn run_repl(db_path: PathBuf) -> Result<()> {
    let mut repl = Repl::new(db_path)?;
    repl.run()
}

use crate::db::{Db, DbRequest, DbResponse, QueryParams};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use tui_textarea::{CursorMove, Input, TextArea};

#[derive(Debug, PartialEq)]
pub enum InputMode {
    Normal,
    Insert,
}

#[derive(Debug, PartialEq)]
pub enum Focus {
    Sidebar,
    Results,
    Editor,
}

#[derive(Debug, PartialEq)]
pub enum MainTab {
    Data,
    Query,
}

pub struct App<'a> {
    pub db: Db,
    pub db_rx: Receiver<DbResponse>,

    pub input_mode: InputMode,
    pub focus: Focus,
    pub active_tab: MainTab,
    pub should_quit: bool,

    pub tables: Vec<String>,
    pub selected_table_index: usize,
    pub current_query_results: Option<QueryParams>,
    pub last_error: Option<String>,
    pub messages: Vec<String>,

    pub query_textarea: TextArea<'a>,
    pub table_scroll_state: (usize, usize),
}

impl<'a> App<'a> {
    pub fn new(db_path: PathBuf) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let db = Db::new(db_path, tx);

        let mut textarea = TextArea::default();
        textarea.set_placeholder_text("Enter SQL query... (Press 'i' to edit, Ctrl+Enter to run)");

        db.send(DbRequest::GetTables);

        Self {
            db,
            db_rx: rx,
            input_mode: InputMode::Normal,
            focus: Focus::Sidebar,
            active_tab: MainTab::Query, // Default to Query like Heidi? Or Data? Let's say Query.
            should_quit: false,
            tables: Vec::new(),
            selected_table_index: 0,
            current_query_results: None,
            last_error: None,
            messages: vec!["Ready".to_string()],
            query_textarea: textarea,
            table_scroll_state: (0, 0),
        }
    }

    pub fn log(&mut self, msg: String) {
        self.messages.push(msg);
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }
    }

    pub fn on_tick(&mut self) {
        while let Ok(msg) = self.db_rx.try_recv() {
            match msg {
                DbResponse::TablesList(tables) => {
                    self.tables = tables;
                    if self.selected_table_index >= self.tables.len() {
                        self.selected_table_index = 0;
                    }
                }
                DbResponse::QueryResult(results) => {
                    self.current_query_results = Some(results);
                    self.log("Query executed successfully".to_string());
                    self.last_error = None;
                    self.table_scroll_state = (0, 0);
                    self.focus = Focus::Results;
                }
                DbResponse::RowsAffected(n) => {
                    self.current_query_results = None;
                    self.log(format!("Rows affected: {}", n));
                    self.last_error = None;
                    self.db.send(DbRequest::GetTables);
                }
                DbResponse::Error(e) => {
                    self.last_error = Some(e.clone());
                    self.log(format!("Error: {}", e));
                }
            }
        }
    }

    pub fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Sidebar => Focus::Results, // Map Results logic to Current Tab Main Element?
            // If Data tab: Results is the grid.
            // If Query tab: Editor is top?
            // Keep cycle simple: Sidebar -> Results -> Editor -> Sidebar
            // But if Data tab, "Editor" doesn't exist?
            // Handle logical focus based on tab?
            Focus::Results => {
                if self.active_tab == MainTab::Query {
                    Focus::Editor
                } else {
                    Focus::Sidebar
                }
            }
            Focus::Editor => Focus::Sidebar,
        };
    }

    pub fn next_tab(&mut self) {
        self.active_tab = match self.active_tab {
            MainTab::Data => MainTab::Query,
            MainTab::Query => MainTab::Data,
        };
        // Reset focus to appropriate element
        match self.active_tab {
            MainTab::Data => self.focus = Focus::Results,
            MainTab::Query => self.focus = Focus::Editor,
        }
    }

    pub fn on_up(&mut self) {
        match self.focus {
            Focus::Sidebar => self.previous_table(),
            Focus::Results => self.scroll_up(),
            Focus::Editor => self.query_textarea.move_cursor(CursorMove::Up),
        }
    }

    pub fn on_down(&mut self) {
        match self.focus {
            Focus::Sidebar => self.next_table(),
            Focus::Results => self.scroll_down(),
            Focus::Editor => self.query_textarea.move_cursor(CursorMove::Down),
        }
    }

    pub fn on_left(&mut self) {
        if self.focus == Focus::Editor {
            self.query_textarea.move_cursor(CursorMove::Back);
        }
    }

    pub fn on_right(&mut self) {
        if self.focus == Focus::Editor {
            self.query_textarea.move_cursor(CursorMove::Forward);
        }
    }

    fn next_table(&mut self) {
        if !self.tables.is_empty() {
            self.selected_table_index = (self.selected_table_index + 1) % self.tables.len();
        }
    }

    fn previous_table(&mut self) {
        if !self.tables.is_empty() {
            if self.selected_table_index == 0 {
                self.selected_table_index = self.tables.len() - 1;
            } else {
                self.selected_table_index -= 1;
            }
        }
    }

    fn scroll_down(&mut self) {
        if let Some(results) = &self.current_query_results {
            if self.table_scroll_state.1 < results.rows.len().saturating_sub(1) {
                self.table_scroll_state.1 += 1;
            }
        }
    }

    fn scroll_up(&mut self) {
        if self.table_scroll_state.1 > 0 {
            self.table_scroll_state.1 -= 1;
        }
    }

    pub fn execute_selected_table_query(&mut self) {
        if let Some(table) = self.tables.get(self.selected_table_index) {
            let sql = format!("SELECT * FROM {}", table);
            self.log(format!("Executing: {}", sql));
            self.db.send(DbRequest::ExecuteQuery(sql.clone()));
            self.query_textarea = TextArea::from(vec![sql]);
        }
    }

    pub fn execute_custom_query(&mut self) {
        let lines = self.query_textarea.lines();
        let query = lines.join("\n");
        if !query.trim().is_empty() {
            self.log("Executing custom query...".to_string());
            self.db.send(DbRequest::ExecuteQuery(query));
        }
    }

    pub fn autocomplete(&mut self) {
        let (row, col) = self.query_textarea.cursor();
        let lines = self.query_textarea.lines();
        if row >= lines.len() {
            return;
        }

        let line = &lines[row];
        if col == 0 {
            return;
        }

        let prefix_end = col;
        let mut prefix_start = col;

        for (i, c) in line[..col].char_indices().rev() {
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            prefix_start = i;
        }

        if prefix_start == prefix_end {
            return;
        }

        let prefix = &line[prefix_start..prefix_end];
        let prefix_lower = prefix.to_lowercase();

        let mut candidates = vec![
            "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE",
            "DROP", "CREATE", "TABLE", "ORDER", "BY", "LIMIT", "JOIN", "ON", "GROUP", "HAVING",
            "AS", "AND", "OR", "NOT", "NULL", "PRIMARY", "KEY", "INTEGER", "TEXT", "REAL",
        ];

        let table_refs: Vec<&str> = self.tables.iter().map(|s| s.as_str()).collect();
        candidates.extend(table_refs);

        let mut matches: Vec<&str> = candidates
            .into_iter()
            .filter(|c| c.to_lowercase().starts_with(&prefix_lower))
            .collect();

        if !matches.is_empty() {
            matches.sort();
            let completion = matches[0];

            // Delete suffix via Backspace
            for _ in 0..prefix.len() {
                self.query_textarea.input(Input::from(KeyEvent::new(
                    KeyCode::Backspace,
                    KeyModifiers::NONE,
                )));
            }
            self.query_textarea.insert_str(completion);
        }
    }
}

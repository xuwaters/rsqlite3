use crate::db::{Db, DbRequest, DbResponse, QueryParams};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use tui_textarea::TextArea;

#[derive(Debug, PartialEq)]
pub enum Focus {
    Sidebar,
    Results,
    Editor,
    History,
}

#[derive(Debug, PartialEq)]
pub enum MainTab {
    Data,
    Query,
    Structure,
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

    pub editor: TextArea<'a>,
    pub table_scroll_state: (usize, usize),

    // New fields
    pub structure: Option<crate::db::SchemaInfo>,
    pub query_history: Vec<String>,
    pub history_scroll_state: usize,
}

impl<'a> App<'a> {
    pub fn new(db_path: PathBuf) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let db = Db::new(db_path, tx);

        let mut editor = TextArea::default();
        editor.insert_str("SELECT * FROM sqlite_master;");

        db.send(DbRequest::GetTables);

        Self {
            db,
            db_rx: rx,
            input_mode: InputMode::Normal,
            focus: Focus::Sidebar,
            active_tab: MainTab::Query,
            should_quit: false,
            tables: Vec::new(),
            selected_table_index: 0,
            current_query_results: None,
            last_error: None,
            messages: vec!["Ready".to_string()],
            editor,
            table_scroll_state: (0, 0),
            structure: None,
            query_history: Vec::new(),
            history_scroll_state: 0,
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
                    // self.table_scroll_state = (0, 0); // Don't reset if just refreshing?
                    self.focus = Focus::Results;
                }
                DbResponse::RowsAffected(n) => {
                    self.current_query_results = None;
                    self.log(format!("Rows affected: {}", n));
                    self.last_error = None;
                    self.db.send(DbRequest::GetTables);
                }
                DbResponse::SchemaResult(info) => {
                    self.structure = Some(info);
                    self.log("Schema fetched".to_string());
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
            Focus::Sidebar => Focus::Results,
            Focus::Results => {
                if self.active_tab == MainTab::Query {
                    Focus::Editor
                } else {
                    Focus::Sidebar
                }
            }
            Focus::Editor => Focus::History,
            Focus::History => Focus::Sidebar,
        };
    }

    pub fn next_tab(&mut self) {
        self.active_tab = match self.active_tab {
            MainTab::Data => MainTab::Query,
            MainTab::Query => MainTab::Structure,
            MainTab::Structure => MainTab::Data,
        };
        // Reset focus to appropriate element
        match self.active_tab {
            MainTab::Data => self.focus = Focus::Results,
            MainTab::Query => self.focus = Focus::Editor,
            MainTab::Structure => self.focus = Focus::Results, // Re-use Results focus for structure grid for now
        }
    }

    pub fn on_up(&mut self) {
        match self.focus {
            Focus::Sidebar => self.previous_table(),
            Focus::Results => self.scroll_up(),
            Focus::Editor => {} // Handled by textarea
            Focus::History => self.prev_history(),
        }
    }

    pub fn on_down(&mut self) {
        match self.focus {
            Focus::Sidebar => self.next_table(),
            Focus::Results => self.scroll_down(),
            Focus::Editor => {} // Handled by textarea
            Focus::History => self.next_history(),
        }
    }

    pub fn on_left(&mut self) {
        // Handled by textarea if focus is Editor
    }

    pub fn on_right(&mut self) {
        // Handled by textarea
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
            match self.active_tab {
                MainTab::Structure => {
                    self.db.send(DbRequest::GetSchema(table.clone()));
                    self.log(format!("Fetching schema for: {}", table));
                }
                _ => {
                    let sql = format!("SELECT * FROM {}", table);
                    self.log(format!("Executing: {}", sql));
                    self.db.send(DbRequest::ExecuteQuery(sql.clone()));
                    self.editor = TextArea::default();
                    self.editor.insert_str(&sql);
                }
            }
        }
    }

    pub fn execute_custom_query(&mut self) {
        let lines = self.editor.lines();
        let query = lines.join("\n");
        if !query.trim().is_empty() {
            self.log("Executing custom query...".to_string());
            self.query_history.push(query.clone());
            self.db.send(DbRequest::ExecuteQuery(query));
            // Keep history limited?
            if self.query_history.len() > 50 {
                self.query_history.remove(0);
            }
        }
    }

    // Autocomplete removed for now as tui-textarea handles input differently
    pub fn next_history(&mut self) {
        if !self.query_history.is_empty()
            && self.history_scroll_state < self.query_history.len() - 1
        {
            self.history_scroll_state += 1;
        }
    }

    pub fn prev_history(&mut self) {
        if self.history_scroll_state > 0 {
            self.history_scroll_state -= 1;
        }
    }

    pub fn load_history_to_editor(&mut self) {
        if !self.query_history.is_empty() {
            if let Some(query) = self.query_history.get(self.history_scroll_state) {
                // self.editor.set_text(query.clone()); // Not available in tui-textarea
                self.editor = TextArea::default();
                self.editor.insert_str(query);
                self.focus = Focus::Editor;
                self.log("Loaded query from history".to_string());
            }
        }
    }
}

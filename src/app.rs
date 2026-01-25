use crate::db::{
    CellValue, Db, DbRequest, DbResponse, EditableQueryResult, QueryParams, RowChange, RowState,
};
use crate::dialogs::{
    ColumnField, CreateIndexState, CreateTableState, DeleteTableState, Dialog, ExportDialogState,
    ExportField, ExportFormat, ExportSource, IndexField,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use tui_textarea::TextArea;

#[derive(Debug, PartialEq)]
pub enum MainTab {
    Data,
    Query,
    Structure,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompletionState {
    pub candidates: Vec<String>,
    pub index: usize,
    pub original_prefix: String,
}

#[derive(Debug, PartialEq)]
pub enum Focus {
    Sidebar,
    Results,
    Editor,
    History,
    DataGrid,
    CellEditor,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum EditorMode {
    Normal,
    Edit,
}

pub struct App<'a> {
    pub db: Db,
    pub db_rx: Receiver<DbResponse>,

    pub focus: Focus,
    pub active_tab: MainTab,
    pub should_quit: bool,

    pub tables: Vec<String>,
    pub selected_table_index: usize,
    pub current_query_results: Option<QueryParams>,
    pub last_error: Option<String>,
    pub messages: Vec<String>,

    pub editor: TextArea<'a>,
    pub editor_mode: EditorMode,
    pub table_scroll_state: (usize, usize),

    // Schema and history
    pub structure: Option<crate::db::SchemaInfo>,
    pub query_history: Vec<String>,
    pub history_scroll_state: usize,

    // Data editing fields
    pub editable_data: Option<EditableQueryResult>,
    pub grid_cursor: (usize, usize), // (row, col)
    pub cell_editor: Option<TextArea<'a>>,
    pub pending_changes: Vec<RowChange>,
    pub in_transaction: bool,

    // Dialog state
    pub active_dialog: Dialog,
    pub dialog_input: String,

    // Completion
    pub completion_state: Option<CompletionState>,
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
            focus: Focus::Sidebar,
            active_tab: MainTab::Query,
            should_quit: false,
            tables: Vec::new(),
            selected_table_index: 0,
            current_query_results: None,
            last_error: None,
            messages: vec!["Ready".to_string()],
            editor,
            editor_mode: EditorMode::Normal,
            table_scroll_state: (0, 0),
            structure: None,
            query_history: Vec::new(),
            history_scroll_state: 0,
            editable_data: None,
            grid_cursor: (0, 0),
            cell_editor: None,
            pending_changes: Vec::new(),
            in_transaction: false,
            active_dialog: Dialog::None,
            dialog_input: String::new(),
            completion_state: None,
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
                    self.focus = Focus::Results;
                }
                DbResponse::RowsAffected(n) => {
                    self.current_query_results = None;
                    self.log(format!("Rows affected: {}", n));
                    self.last_error = None;
                    self.db.send(DbRequest::GetTables);
                    // Refresh editable data if in edit mode
                    if self.editable_data.is_some() {
                        if let Some(ref data) = self.editable_data {
                            if let Some(ref table_name) = data.table_name {
                                self.db.send(DbRequest::GetEditableData(table_name.clone()));
                            }
                        }
                    }
                }
                DbResponse::SchemaResult(info) => {
                    self.structure = Some(info);
                    self.log("Schema fetched".to_string());
                }
                DbResponse::EditableData(data) => {
                    self.editable_data = Some(data);
                    self.grid_cursor = (0, 0);
                    self.focus = Focus::DataGrid;
                    self.log("Editable data loaded - Press 'e' or F2 to edit cells".to_string());
                }
                DbResponse::OperationSuccess(msg) => {
                    self.log(msg);
                    self.last_error = None;
                    // Refresh editable data
                    if let Some(ref data) = self.editable_data {
                        if let Some(ref table_name) = data.table_name {
                            self.db.send(DbRequest::GetEditableData(table_name.clone()));
                        }
                    }
                }
                DbResponse::TransactionBegun => {
                    self.in_transaction = true;
                    self.log("Transaction started".to_string());
                }
                DbResponse::TransactionCommitted => {
                    self.in_transaction = false;
                    self.log("Transaction committed".to_string());
                }
                DbResponse::TransactionRolledBack => {
                    self.in_transaction = false;
                    self.log("Transaction rolled back".to_string());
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
            Focus::Sidebar => {
                if self.editable_data.is_some() {
                    Focus::DataGrid
                } else {
                    Focus::Results
                }
            }
            Focus::Results => {
                if self.active_tab == MainTab::Query {
                    Focus::Editor
                } else {
                    Focus::Sidebar
                }
            }
            Focus::DataGrid => {
                if self.active_tab == MainTab::Query {
                    Focus::Editor
                } else {
                    Focus::Sidebar
                }
            }
            Focus::Editor => Focus::History,
            Focus::History => Focus::Sidebar,
            Focus::CellEditor => Focus::DataGrid, // ESC will use this
        };
    }

    pub fn prev_tab(&mut self) {
        self.active_tab = match self.active_tab {
            MainTab::Data => MainTab::Structure,
            MainTab::Query => MainTab::Data,
            MainTab::Structure => MainTab::Query,
        };
        // Reset focus to appropriate element
        match self.active_tab {
            MainTab::Data => self.focus = Focus::Results,
            MainTab::Query => self.focus = Focus::Editor,
            MainTab::Structure => self.focus = Focus::Results, // Re-use Results focus for structure grid for now
        }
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
            Focus::DataGrid => self.navigate_grid_up(),
            Focus::CellEditor => {} // Handled by cell editor textarea
        }
    }

    pub fn on_down(&mut self) {
        match self.focus {
            Focus::Sidebar => self.next_table(),
            Focus::Results => self.scroll_down(),
            Focus::Editor => {} // Handled by textarea
            Focus::History => self.next_history(),
            Focus::DataGrid => self.navigate_grid_down(),
            Focus::CellEditor => {} // Handled by cell editor textarea
        }
    }

    pub fn on_left(&mut self) {
        match self.focus {
            Focus::DataGrid => self.navigate_grid_left(),
            _ => {} // Handled by textarea if focus is Editor
        }
    }

    pub fn on_right(&mut self) {
        match self.focus {
            Focus::DataGrid => self.navigate_grid_right(),
            _ => {} // Handled by textarea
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
        log::debug!(
            "execute_custom_query called - query length: {} chars, trimmed empty: {}",
            query.len(),
            query.trim().is_empty()
        );
        if !query.trim().is_empty() {
            log::info!("Executing query: {}", query);
            self.log("Executing custom query...".to_string());
            self.query_history.push(query.clone());
            self.db.send(DbRequest::ExecuteQuery(query));
            // Keep history limited?
            if self.query_history.len() > 50 {
                self.query_history.remove(0);
            }
        } else {
            log::debug!("Query was empty, not executing");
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
                self.editor = TextArea::default();
                self.editor.insert_str(query);
                self.focus = Focus::Editor;
                self.log("Loaded query from history".to_string());
            }
        }
    }

    pub fn handle_tab_completion(&mut self) {
        let (candidate, prefix) = if let Some(state) = &mut self.completion_state {
            // Already completing, cycle to next
            state.index = (state.index + 1) % state.candidates.len();
            let candidate = state.candidates[state.index].clone();
            let prefix = state.original_prefix.clone();
            (Some(candidate), Some(prefix))
        } else {
            (None, None)
        };

        if let (Some(candidate), Some(prefix)) = (candidate, prefix) {
            self.apply_completion(&candidate, &prefix);
            return;
        }

        // If we are here, we weren't completing. Start new completion.
        let (prefix, _) = self.get_word_under_cursor();
        if prefix.trim().is_empty() {
            self.editor.insert_char('\t');
            return;
        }

        let candidates = self.get_completions(&prefix);
        if candidates.is_empty() {
            self.editor.insert_char('\t');
        } else {
            let state = CompletionState {
                candidates: candidates.clone(),
                index: 0,
                original_prefix: prefix.clone(),
            };
            self.apply_completion(&candidates[0], &prefix);
            self.completion_state = Some(state);
        }
    }

    pub fn reset_completion(&mut self) {
        self.completion_state = None;
    }

    fn get_word_under_cursor(&self) -> (String, (usize, usize)) {
        let cursor = self.editor.cursor();
        let (row, col) = cursor;
        let lines = self.editor.lines();
        if row >= lines.len() {
            return (String::new(), cursor);
        }

        let line = &lines[row];
        // Find start of word
        let mut start = col;
        while start > 0 {
            let c = line.chars().nth(start - 1).unwrap_or(' ');
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            start -= 1;
        }

        let prefix = line.chars().skip(start).take(col - start).collect();
        (prefix, (row, start))
    }

    fn get_completions(&self, prefix: &str) -> Vec<String> {
        let prefix_upper = prefix.to_uppercase();
        let mut candidates = Vec::new();

        // SQL Keywords
        let keywords = vec![
            "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE",
            "CREATE", "TABLE", "DROP", "ALTER", "INDEX", "PRIMARY", "KEY", "FOREIGN", "KEY",
            "LEFT", "OUTER", "JOIN", "INNER", "JOIN", "ORDER", "BY", "GROUP", "BY", "LIMIT",
            "OFFSET", "AND", "OR", "NOT", "NULL", "LIKE", "IN", "BETWEEN", "EXISTS", "CASE",
            "WHEN", "THEN", "ELSE", "END", "AS", "DISTINCT", "ON", "COUNT", "SUM", "AVG", "MIN",
            "MAX",
        ];

        for kw in keywords {
            if kw.to_uppercase().starts_with(&prefix_upper) {
                candidates.push(kw.to_string());
            }
        }

        // Table names
        for table in &self.tables {
            if table.to_uppercase().starts_with(&prefix_upper) {
                candidates.push(table.clone());
            }
        }

        candidates.sort();
        candidates.dedup();
        candidates
    }

    fn apply_completion(&mut self, candidate: &str, prefix: &str) {
        // Delete the prefix
        for _ in 0..prefix.len() {
            self.editor.move_cursor(tui_textarea::CursorMove::Back);
            self.editor.delete_char();
        }
        // Insert the candidate
        self.editor.insert_str(candidate);
    }

    // === Data Editing Methods ===

    pub fn enter_edit_mode_for_table(&mut self) {
        if let Some(table) = self.tables.get(self.selected_table_index).cloned() {
            self.log(format!("Loading editable data for: {}", table));
            self.db.send(DbRequest::GetEditableData(table));
        }
    }

    pub fn navigate_grid_up(&mut self) {
        if self.grid_cursor.0 > 0 {
            self.grid_cursor.0 -= 1;
        }
    }

    pub fn navigate_grid_down(&mut self) {
        if let Some(data) = &self.editable_data {
            if self.grid_cursor.0 < data.rows.len().saturating_sub(1) {
                self.grid_cursor.0 += 1;
            }
        }
    }

    pub fn navigate_grid_left(&mut self) {
        if self.grid_cursor.1 > 0 {
            self.grid_cursor.1 -= 1;
        }
    }

    pub fn navigate_grid_right(&mut self) {
        if let Some(data) = &self.editable_data {
            if self.grid_cursor.1 < data.columns.len().saturating_sub(1) {
                self.grid_cursor.1 += 1;
            }
        }
    }

    pub fn enter_cell_edit(&mut self) {
        if let Some(data) = &self.editable_data {
            if let Some(row) = data.rows.get(self.grid_cursor.0) {
                if let Some(cell) = row.cells.get(self.grid_cursor.1) {
                    let mut editor = TextArea::default();
                    if !cell.is_null {
                        editor.insert_str(&cell.value);
                    }
                    self.cell_editor = Some(editor);
                    self.focus = Focus::CellEditor;
                }
            }
        }
    }

    pub fn save_cell_edit(&mut self) {
        if let Some(editor) = &self.cell_editor {
            let new_value = editor.lines().join("\n");

            if let Some(data) = &mut self.editable_data {
                if let Some(row) = data.rows.get_mut(self.grid_cursor.0) {
                    if let Some(cell) = row.cells.get_mut(self.grid_cursor.1) {
                        let old_value = cell.value.clone();

                        if new_value != old_value {
                            cell.value = new_value.clone();
                            cell.is_modified = true;
                            cell.is_null = new_value.trim().is_empty()
                                || new_value.eq_ignore_ascii_case("null");

                            // Mark row as modified
                            if row.row_state == RowState::Unchanged {
                                row.row_state = RowState::Modified;
                            }

                            self.log(format!(
                                "Cell modified at ({}, {})",
                                self.grid_cursor.0, self.grid_cursor.1
                            ));
                        }
                    }
                }
            }
        }

        self.cell_editor = None;
        self.focus = Focus::DataGrid;
    }

    pub fn cancel_cell_edit(&mut self) {
        self.cell_editor = None;
        self.focus = Focus::DataGrid;
        self.log("Cell edit cancelled".to_string());
    }

    pub fn insert_new_row(&mut self) {
        if let Some(data) = &mut self.editable_data {
            let new_cells: Vec<CellValue> = data
                .columns
                .iter()
                .map(|col| CellValue {
                    value: String::new(),
                    data_type: col.data_type.clone(),
                    is_null: true,
                    is_modified: false,
                })
                .collect();

            let new_row = crate::db::Row {
                cells: new_cells,
                row_state: RowState::Inserted,
                original_pk_values: Vec::new(),
            };

            data.rows.push(new_row);
            self.grid_cursor = (data.rows.len() - 1, 0);
            self.log("New row inserted - edit cells and commit changes".to_string());
        }
    }

    pub fn delete_selected_row(&mut self) {
        if let Some(data) = &mut self.editable_data {
            if let Some(row) = data.rows.get_mut(self.grid_cursor.0) {
                match row.row_state {
                    RowState::Inserted => {
                        // Remove newly inserted rows immediately
                        data.rows.remove(self.grid_cursor.0);
                        if self.grid_cursor.0 >= data.rows.len() && self.grid_cursor.0 > 0 {
                            self.grid_cursor.0 -= 1;
                        }
                        self.log("New row removed".to_string());
                    }
                    _ => {
                        // Mark existing rows for deletion
                        row.row_state = RowState::Deleted;
                        self.log("Row marked for deletion - commit to apply".to_string());
                    }
                }
            }
        }
    }

    pub fn commit_all_changes(&mut self) {
        let changes_and_table = if let Some(data) = &self.editable_data {
            let mut changes = Vec::new();

            for row in &data.rows {
                if row.row_state == RowState::Unchanged {
                    continue;
                }

                let mut values = HashMap::new();

                for (i, cell) in row.cells.iter().enumerate() {
                    if let Some(col) = data.columns.get(i) {
                        values.insert(
                            col.name.clone(),
                            if cell.is_null {
                                "NULL".to_string()
                            } else {
                                cell.value.clone()
                            },
                        );
                    }
                }

                changes.push(RowChange {
                    row_state: row.row_state.clone(),
                    pk_values: row.original_pk_values.clone(),
                    values,
                });
            }

            if changes.is_empty() {
                None
            } else {
                data.table_name.clone().map(|table| (table, changes))
            }
        } else {
            None
        };

        match changes_and_table {
            Some((table_name, changes)) => {
                self.log(format!("Committing {} changes...", changes.len()));
                self.db.send(DbRequest::CommitChanges {
                    table: table_name,
                    changes,
                });
                self.pending_changes.clear();
            }
            None => {
                self.log("No changes to commit".to_string());
            }
        }
    }

    pub fn rollback_changes(&mut self) {
        let table_name = self
            .editable_data
            .as_ref()
            .and_then(|data| data.table_name.clone());

        if let Some(table_name) = table_name {
            self.log("Rolling back changes...".to_string());
            self.db.send(DbRequest::GetEditableData(table_name));
            self.pending_changes.clear();
        }
    }

    pub fn exit_edit_mode(&mut self) {
        self.editable_data = None;
        self.cell_editor = None;
        self.pending_changes.clear();
        self.focus = Focus::Results;
        self.log("Exited edit mode".to_string());
    }

    // === Dialog Management ===

    pub fn open_create_table_dialog(&mut self) {
        self.active_dialog = Dialog::CreateTable(CreateTableState::new());
        self.dialog_input = String::new();
        self.log("Create Table dialog opened".to_string());
    }

    pub fn open_delete_table_dialog(&mut self) {
        if let Some(table) = self.tables.get(self.selected_table_index).cloned() {
            self.active_dialog = Dialog::DeleteTable(DeleteTableState { table_name: table });
            self.log("Delete Table dialog opened".to_string());
        }
    }

    pub fn open_create_index_dialog(&mut self) {
        if let Some(table) = self.tables.get(self.selected_table_index).cloned() {
            self.active_dialog = Dialog::CreateIndex(CreateIndexState::new(table));
            self.dialog_input = String::new();
            self.log("Create Index dialog opened".to_string());
        }
    }

    pub fn close_dialog(&mut self) {
        self.active_dialog = Dialog::None;
        self.dialog_input.clear();
    }

    pub fn handle_create_table_input(&mut self, c: char) {
        match &mut self.active_dialog {
            Dialog::CreateTable(state) => match state.editing_field {
                ColumnField::TableName => {
                    state.builder.name.push(c);
                }
                ColumnField::Name => {
                    if let Some(col) = state.builder.columns.get_mut(state.selected_column_index) {
                        col.name.push(c);
                    }
                }
                ColumnField::Type => {
                    if let Some(col) = state.builder.columns.get_mut(state.selected_column_index) {
                        col.data_type.push(c);
                    }
                }
                ColumnField::Default => {
                    if let Some(col) = state.builder.columns.get_mut(state.selected_column_index) {
                        if col.default_value.is_none() {
                            col.default_value = Some(String::new());
                        }
                        if let Some(default) = &mut col.default_value {
                            default.push(c);
                        }
                    }
                }
                _ => {}
            },
            Dialog::ExportData(state) => {
                if state.editing_field == ExportField::FilePath {
                    state.file_path.push(c);
                }
            }
            Dialog::CreateIndex(state) => match state.editing_field {
                IndexField::Name => {
                    state.index.name.push(c);
                }
                IndexField::Columns => {
                    if let Some(last_col) = state.index.columns.last_mut() {
                        last_col.push(c);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    pub fn handle_create_table_backspace(&mut self) {
        match &mut self.active_dialog {
            Dialog::CreateTable(state) => match state.editing_field {
                ColumnField::TableName => {
                    state.builder.name.pop();
                }
                ColumnField::Name => {
                    if let Some(col) = state.builder.columns.get_mut(state.selected_column_index) {
                        col.name.pop();
                    }
                }
                ColumnField::Type => {
                    if let Some(col) = state.builder.columns.get_mut(state.selected_column_index) {
                        col.data_type.pop();
                    }
                }
                ColumnField::Default => {
                    if let Some(col) = state.builder.columns.get_mut(state.selected_column_index) {
                        if let Some(default) = &mut col.default_value {
                            default.pop();
                        }
                    }
                }
                _ => {}
            },
            Dialog::ExportData(state) => {
                if state.editing_field == ExportField::FilePath {
                    state.file_path.pop();
                }
            }
            Dialog::CreateIndex(state) => match state.editing_field {
                IndexField::Name => {
                    state.index.name.pop();
                }
                IndexField::Columns => {
                    if let Some(last_col) = state.index.columns.last_mut() {
                        last_col.pop();
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    pub fn submit_create_table(&mut self) {
        let validation_and_builder = if let Dialog::CreateTable(state) = &self.active_dialog {
            match state.builder.validate() {
                Ok(_) => Some((Ok(()), state.builder.clone())),
                Err(e) => Some((Err(e), state.builder.clone())),
            }
        } else {
            None
        };

        if let Some((result, builder)) = validation_and_builder {
            match result {
                Ok(_) => {
                    self.log(format!("Creating table '{}'...", builder.name));
                    self.db.send(DbRequest::CreateTable(builder));
                    self.close_dialog();
                }
                Err(e) => {
                    self.log(format!("Validation error: {}", e));
                }
            }
        }
    }

    pub fn submit_delete_table(&mut self) {
        let table_name = if let Dialog::DeleteTable(state) = &self.active_dialog {
            Some(state.table_name.clone())
        } else {
            None
        };

        if let Some(table_name) = table_name {
            self.log(format!("Deleting table '{}'...", table_name));
            self.db.send(DbRequest::DropTable(table_name));
            self.close_dialog();
        }
    }

    pub fn submit_create_index(&mut self) {
        let index_data = if let Dialog::CreateIndex(state) = &self.active_dialog {
            if !state.index.name.is_empty() && !state.index.columns.is_empty() {
                Some((state.table_name.clone(), state.index.clone()))
            } else {
                None
            }
        } else {
            None
        };

        match index_data {
            Some((table, index)) => {
                self.log(format!("Creating index '{}'...", index.name));
                self.db.send(DbRequest::CreateIndex { table, index });
                self.close_dialog();
            }
            None => {
                self.log("Index name and columns are required".to_string());
            }
        }
    }

    pub fn handle_dialog_navigation_down(&mut self) {
        match &mut self.active_dialog {
            Dialog::CreateTable(state) => {
                state.next_column();
            }
            _ => {}
        }
    }

    pub fn handle_dialog_navigation_up(&mut self) {
        match &mut self.active_dialog {
            Dialog::CreateTable(state) => {
                state.prev_column();
            }
            _ => {}
        }
    }

    pub fn handle_dialog_tab(&mut self) {
        match &mut self.active_dialog {
            Dialog::CreateTable(state) => {
                state.next_field();
            }
            Dialog::CreateIndex(state) => {
                state.next_field();
            }
            Dialog::ExportData(state) => {
                state.next_field();
            }
            _ => {}
        }
    }

    pub fn handle_dialog_toggle(&mut self) {
        match &mut self.active_dialog {
            Dialog::CreateTable(state) => match state.editing_field {
                ColumnField::NotNull => state.toggle_not_null(),
                ColumnField::PrimaryKey => state.toggle_primary_key(),
                ColumnField::AutoIncrement => state.toggle_auto_increment(),
                _ => {}
            },
            Dialog::CreateIndex(state) => {
                state.toggle_unique();
            }
            Dialog::ExportData(state) => match state.editing_field {
                ExportField::Format => state.cycle_format(),
                ExportField::IncludeSchema => state.toggle_include_schema(),
                _ => {}
            },
            _ => {}
        }
    }

    pub fn add_column_to_dialog(&mut self) {
        if let Dialog::CreateTable(ref mut state) = self.active_dialog {
            state.add_column();
        }
    }

    pub fn remove_column_from_dialog(&mut self) {
        if let Dialog::CreateTable(ref mut state) = self.active_dialog {
            state.remove_current_column();
        }
    }

    // === Export Methods ===

    pub fn open_export_dialog(&mut self) {
        // Determine export source based on current state
        let source = if self.current_query_results.is_some() {
            ExportSource::CurrentResults
        } else if let Some(table) = self.tables.get(self.selected_table_index).cloned() {
            ExportSource::CurrentTable(table)
        } else {
            ExportSource::AllTables
        };

        self.active_dialog = Dialog::ExportData(ExportDialogState::new(source));
        self.log("Export dialog opened".to_string());
    }

    pub fn submit_export(&mut self) {
        let export_params = if let Dialog::ExportData(state) = &self.active_dialog {
            Some((
                state.format.clone(),
                state.file_path.clone(),
                state.source.clone(),
                state.include_schema,
            ))
        } else {
            None
        };

        if let Some((format, path, source, include_schema)) = export_params {
            match source {
                ExportSource::CurrentResults => {
                    // Export current query results
                    if let Some(_results) = &self.current_query_results {
                        // Build a SELECT query from results (simplified - just export current view)
                        let sql = self.editor.lines().join("\n");
                        match format {
                            ExportFormat::Csv => {
                                self.log(format!("Exporting results to CSV: {}", path));
                                self.db.send(DbRequest::ExportCsv { sql, path });
                            }
                            ExportFormat::Json => {
                                self.log(format!("Exporting results to JSON: {}", path));
                                self.db.send(DbRequest::ExportJson { sql, path });
                            }
                            ExportFormat::SqlDump => {
                                self.log("SQL dump not available for query results".to_string());
                            }
                        }
                    }
                }
                ExportSource::CurrentTable(table_name) => {
                    let sql = format!("SELECT * FROM {}", table_name);
                    match format {
                        ExportFormat::Csv => {
                            self.log(format!("Exporting table '{}' to CSV: {}", table_name, path));
                            self.db.send(DbRequest::ExportCsv { sql, path });
                        }
                        ExportFormat::Json => {
                            self.log(format!(
                                "Exporting table '{}' to JSON: {}",
                                table_name, path
                            ));
                            self.db.send(DbRequest::ExportJson { sql, path });
                        }
                        ExportFormat::SqlDump => {
                            self.log(format!("Exporting table '{}' to SQL: {}", table_name, path));
                            self.db.send(DbRequest::ExportSqlDump {
                                tables: Some(vec![table_name]),
                                path,
                                include_data: include_schema,
                            });
                        }
                    }
                }
                ExportSource::AllTables => {
                    self.log(format!("Exporting all tables to SQL: {}", path));
                    self.db.send(DbRequest::ExportSqlDump {
                        tables: None,
                        path,
                        include_data: include_schema,
                    });
                }
            }

            self.close_dialog();
        } else {
            self.log("Invalid export parameters".to_string());
        }
    }
}

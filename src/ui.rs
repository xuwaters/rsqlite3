use crate::app::{App, Focus, MainTab};
use crate::db::RowState;
use crate::dialogs::{ColumnField, Dialog};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Row, Table, Tabs},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    // Global Layout: Top (Tabs+Content) | Middle (Logs) | Bottom (Status Bar)
    let global_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Main Content
            Constraint::Length(6), // Logs
            Constraint::Length(3), // Status Bar
        ])
        .split(f.area());

    // Main Content: Sidebar (Left) | Main Panel (Right)
    let content_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20), // Sidebar
            Constraint::Percentage(80), // Main Panel
        ])
        .split(global_chunks[0]);

    // -- Sidebar --
    let items: Vec<ListItem> = app
        .tables
        .iter()
        .map(|t| ListItem::new(Line::from(vec![Span::raw(t)])))
        .collect();

    let sidebar_border_style = if app.focus == Focus::Sidebar {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };

    let mut state = ListState::default();
    state.select(Some(app.selected_table_index));

    let tables_list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Database ")
                .border_style(sidebar_border_style),
        )
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Cyan),
        )
        .highlight_symbol("> ");

    f.render_stateful_widget(tables_list, content_chunks[0], &mut state);

    // -- Main Panel Layout --
    // Top: Tabs
    // Middle: Content
    let main_panel_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Tabs
            Constraint::Min(0),    // Content
        ])
        .split(content_chunks[1]);

    // 1. Tabs
    let tab_titles = vec![" Data ", " Query ", " Structure "];
    let active_tab_index = match app.active_tab {
        MainTab::Data => 0,
        MainTab::Query => 1,
        MainTab::Structure => 2,
    };

    let tabs = Tabs::new(tab_titles)
        .block(Block::default().borders(Borders::ALL).title(" Views "))
        .select(active_tab_index)
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );

    f.render_widget(tabs, main_panel_chunks[0]);

    // 2. Content
    let content_area = main_panel_chunks[1];

    match app.active_tab {
        MainTab::Data => {
            // Draw editable grid if in edit mode, otherwise normal results table
            if app.editable_data.is_some() {
                draw_editable_grid(f, app, content_area);
            } else {
                draw_results_table(f, app, content_area);
            }
        }
        MainTab::Query => {
            // Split: Editor | History (Top) | Results (Bottom)
            // Wait, "Query History" typically side-by-side with Editor or separate.
            // Let's do:
            // Top: Editor (70%) | History (30%)
            // Bottom: Results

            let query_vertical_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(50), // Editor + History
                    Constraint::Percentage(50), // Results
                ])
                .split(content_area);

            let query_top_horizontal = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(70), // Editor
                    Constraint::Percentage(30), // History
                ])
                .split(query_vertical_chunks[0]);

            draw_query_editor(f, app, query_top_horizontal[0]);
            draw_query_history(f, app, query_top_horizontal[1]);
            draw_results_table(f, app, query_vertical_chunks[1]);
        }
        MainTab::Structure => {
            draw_structure_view(f, app, content_area);
        }
    }

    // 3. Logs
    draw_logs(f, app, global_chunks[1]);

    // 4. Status Bar
    draw_status_bar(f, app, global_chunks[2]);

    // 5. Cell Editor Overlay (if active)
    if app.focus == Focus::CellEditor && app.cell_editor.is_some() {
        draw_cell_editor_overlay(f, app);
    }

    // 6. Dialog Overlay (if active)
    if app.active_dialog != Dialog::None {
        draw_dialog_overlay(f, app);
    }
}

fn draw_query_editor(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let editor_border_style = if app.focus == Focus::Editor {
        Style::default().fg(Color::Green)
    } else {
        Style::default()
    };

    let title = match app.editor_mode {
        crate::app::EditorMode::Normal => " SQL Query (Normal) - 'i': Edit | Enter: Run ",
        crate::app::EditorMode::Edit => " SQL Query (Edit) - ESC: Normal Mode ",
    };

    if app.editor_mode == crate::app::EditorMode::Normal {
        app.editor
            .set_cursor_style(Style::default().add_modifier(Modifier::REVERSED));
    } else {
        app.editor
            .set_cursor_style(Style::default().bg(Color::Blue));
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(editor_border_style);

    app.editor.set_block(block);
    f.render_widget(&app.editor, area);
}

fn draw_results_table(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let table_border_style = if app.focus == Focus::Results {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };

    if let Some(results) = &app.current_query_results {
        let col_count = results.columns.len();
        let constraints = if col_count > 0 {
            vec![Constraint::Ratio(1, col_count as u32); col_count]
        } else {
            vec![Constraint::Percentage(100)]
        };

        let header_cells = results.columns.iter().map(|h| {
            ratatui::widgets::Cell::from(h.as_str()).style(Style::default().fg(Color::Yellow))
        });
        let header = Row::new(header_cells).height(1).bottom_margin(1);

        let rows = results.rows.iter().skip(app.table_scroll_state.1).map(|r| {
            let cells = r.iter().map(|c| ratatui::widgets::Cell::from(c.as_str()));
            Row::new(cells).height(1)
        });

        let table = Table::new(rows, constraints)
            .header(header)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Results ")
                    .border_style(table_border_style),
            )
            .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        f.render_widget(table, area);
    } else {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Results ")
            .border_style(table_border_style);
        let text = if let Some(err) = &app.last_error {
            Paragraph::new(err.clone())
                .style(Style::default().fg(Color::Red))
                .block(block)
        } else {
            Paragraph::new("No results to display.").block(block)
        };
        f.render_widget(text, area);
    }
}

fn draw_logs(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    // Take the last (height - 2) messages
    let log_height = area.height as usize - 2;
    let skip = app.messages.len().saturating_sub(log_height);

    let log_items: Vec<ListItem> = app
        .messages
        .iter()
        .skip(skip)
        .map(|m| {
            let style = if m.starts_with("Error") {
                Style::default().fg(Color::Red)
            } else if m.starts_with("Executing") {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(vec![Span::styled(m, style)]))
        })
        .collect();

    let logs_block =
        List::new(log_items).block(Block::default().borders(Borders::ALL).title(" Logs "));

    f.render_widget(logs_block, area);
}

fn draw_structure_view(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    if let Some(info) = &app.structure {
        // Simple list of columns for now
        // Header
        let header_cells = ["CID", "Name", "Type", "NotNull", "Default", "PK"]
            .iter()
            .map(|h| ratatui::widgets::Cell::from(*h).style(Style::default().fg(Color::Yellow)));
        let header = Row::new(header_cells).height(1).bottom_margin(1);

        // Rows
        let rows = info.columns.iter().map(|col| {
            let cells = vec![
                col.cid.to_string(),
                col.name.clone(),
                col.type_.clone(),
                col.notnull.to_string(),
                col.dflt_value.clone().unwrap_or_else(|| "NULL".to_string()),
                col.pk.to_string(),
            ];
            Row::new(cells.into_iter().map(ratatui::widgets::Cell::from))
        });

        // Define constraints based on content
        let constraints = vec![
            Constraint::Length(4),      // CID
            Constraint::Percentage(20), // Name
            Constraint::Percentage(15), // Type
            Constraint::Length(10),     // NotNull
            Constraint::Percentage(15), // Default
            Constraint::Length(5),      // PK
        ];

        let table = Table::new(rows, constraints).header(header).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Table Structure "),
        );

        f.render_widget(table, area);
    } else {
        let p = Paragraph::new("No schema loaded. Select a table and switch to Structure tab.")
            .block(Block::default().borders(Borders::ALL).title(" Structure "));
        f.render_widget(p, area);
    }
}

fn draw_query_history(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let items: Vec<ListItem> = app
        .query_history
        .iter()
        .map(|q| ListItem::new(Line::from(vec![Span::raw(q)])))
        .collect();

    let block = Block::default().borders(Borders::ALL).title(" History ");

    let list = List::new(items).block(block);
    f.render_widget(list, area);
}

fn draw_editable_grid(f: &mut Frame, app: &mut App, area: Rect) {
    let grid_border_style = if app.focus == Focus::DataGrid {
        Style::default().fg(Color::Green)
    } else {
        Style::default()
    };

    if let Some(data) = &app.editable_data {
        let col_count = data.columns.len();
        if col_count == 0 {
            return;
        }

        let constraints = vec![Constraint::Ratio(1, col_count as u32); col_count];

        // Header row
        let header_cells = data.columns.iter().map(|h| {
            let pk_indicator = if h.is_pk { " 🔑" } else { "" };
            ratatui::widgets::Cell::from(format!("{}{}", h.name, pk_indicator)).style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
        });
        let header = Row::new(header_cells).height(1).bottom_margin(1);

        // Data rows with state indicators
        let rows = data.rows.iter().enumerate().map(|(row_idx, row)| {
            let is_selected_row = row_idx == app.grid_cursor.0;

            let cells = row.cells.iter().enumerate().map(|(col_idx, cell)| {
                let is_selected_cell = is_selected_row && col_idx == app.grid_cursor.1;

                let cell_value = if cell.is_null {
                    "NULL"
                } else {
                    cell.value.as_str()
                };

                let mut style = Style::default();

                // Cell-level selection
                if is_selected_cell {
                    style = style.bg(Color::DarkGray).add_modifier(Modifier::BOLD);
                }

                // Row state coloring
                match row.row_state {
                    RowState::Modified => {
                        if cell.is_modified {
                            style = style.fg(Color::Yellow);
                        }
                    }
                    RowState::Inserted => {
                        style = style.fg(Color::Green);
                    }
                    RowState::Deleted => {
                        style = style.fg(Color::Red).add_modifier(Modifier::CROSSED_OUT);
                    }
                    RowState::Unchanged => {}
                }

                ratatui::widgets::Cell::from(cell_value).style(style)
            });

            Row::new(cells).height(1)
        });

        let title = format!(
            " Editable Data - '{}' | F2/e: Edit | Insert: New Row | Delete: Delete Row | Ctrl+S: Save | ESC: Exit Edit Mode ",
            data.table_name.as_ref().unwrap_or(&"Unknown".to_string())
        );

        let table = Table::new(rows, constraints).header(header).block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(grid_border_style),
        );

        f.render_widget(table, area);
    }
}

fn draw_cell_editor_overlay(f: &mut Frame, app: &mut App) {
    if let Some(editor) = &app.cell_editor {
        // Create a centered overlay
        let area = f.area();
        let popup_width = area.width.min(60);
        let popup_height = 10;

        let popup_area = Rect {
            x: (area.width.saturating_sub(popup_width)) / 2,
            y: (area.height.saturating_sub(popup_height)) / 2,
            width: popup_width,
            height: popup_height,
        };

        // Clear the background
        f.render_widget(Clear, popup_area);

        // Create the editor block
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Edit Cell - Enter: Save | ESC: Cancel ")
            .border_style(Style::default().fg(Color::Cyan))
            .style(Style::default().bg(Color::Black));

        let mut editor_widget = editor.clone();
        editor_widget.set_block(block);

        f.render_widget(&editor_widget, popup_area);
    }
}

fn draw_status_bar(f: &mut Frame, app: &mut App, area: Rect) {
    let mut status_parts = Vec::new();

    // Edit mode indicator
    // Edit mode indicator
    let mode_text = if app.editable_data.is_some() {
        if app.focus == Focus::CellEditor {
            Span::styled(
                "EDITING CELL",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                "EDITING TABLE",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
        }
    } else {
        Span::styled("BROWSE", Style::default().fg(Color::Cyan))
    };
    status_parts.push(mode_text);
    status_parts.push(Span::raw(" │ "));

    // Pending changes count
    if let Some(data) = &app.editable_data {
        let modified_count = data
            .rows
            .iter()
            .filter(|r| r.row_state != RowState::Unchanged)
            .count();
        if modified_count > 0 {
            status_parts.push(Span::styled(
                format!("{} pending", modified_count),
                Style::default().fg(Color::Yellow),
            ));
            status_parts.push(Span::raw(" │ "));
        }
    }

    // Transaction indicator
    if app.in_transaction {
        status_parts.push(Span::styled(
            "TRANSACTION",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ));
        status_parts.push(Span::raw(" │ "));
    }

    // Row/Column info for editable data
    if let Some(data) = &app.editable_data {
        status_parts.push(Span::raw(format!(
            "Row {}/{} │ Col {}/{}",
            app.grid_cursor.0 + 1,
            data.rows.len(),
            app.grid_cursor.1 + 1,
            data.columns.len()
        )));
    } else if let Some(results) = &app.current_query_results {
        status_parts.push(Span::raw(format!("{} rows", results.rows.len())));
    }

    let status_line = Line::from(status_parts);
    let status_widget = Paragraph::new(status_line)
        .block(Block::default().borders(Borders::ALL).title(" Status "))
        .alignment(Alignment::Left);

    f.render_widget(status_widget, area);
}

fn draw_dialog_overlay(f: &mut Frame, app: &mut App) {
    match &app.active_dialog {
        Dialog::CreateTable(state) => draw_create_table_dialog(f, state),
        Dialog::DeleteTable(state) => draw_delete_table_dialog(f, state),
        Dialog::CreateIndex(state) => draw_create_index_dialog(f, state),
        Dialog::ExportData(state) => draw_export_dialog(f, state),
        Dialog::Confirmation(_) => {} // TODO
        Dialog::None => {}
    }
}

fn draw_create_table_dialog(f: &mut Frame, state: &crate::dialogs::CreateTableState) {
    let area = f.area();

    // Create a large centered dialog
    let dialog_width = area.width.min(80);
    let dialog_height = area.height.min(30);

    let dialog_area = Rect {
        x: (area.width.saturating_sub(dialog_width)) / 2,
        y: (area.height.saturating_sub(dialog_height)) / 2,
        width: dialog_width,
        height: dialog_height,
    };

    // Clear background
    f.render_widget(Clear, dialog_area);

    // Create vertical layout: Title | Table Name | Columns | Preview | Help
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Table name input
            Constraint::Min(10),   // Column list
            Constraint::Length(8), // SQL Preview
            Constraint::Length(3), // Help text
        ])
        .split(dialog_area);

    // Table Name Input
    let table_name_focused = state.editing_field == ColumnField::TableName;
    let table_name_style = if table_name_focused {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let table_name_block = Block::default()
        .borders(Borders::ALL)
        .title(" Table Name ")
        .border_style(table_name_style);

    let table_name_text = Paragraph::new(state.builder.name.as_str()).block(table_name_block);

    f.render_widget(table_name_text, chunks[0]);

    // Column List
    let column_items: Vec<ListItem> = state
        .builder
        .columns
        .iter()
        .enumerate()
        .map(|(i, col)| {
            let is_selected = i == state.selected_column_index;

            let pk_marker = if col.is_primary_key { "🔑 " } else { "" };
            let nn_marker = if col.not_null { "!" } else { "" };
            let ai_marker = if col.auto_increment { "+" } else { "" };

            let text = format!(
                "{}{} {} {}{}{}",
                pk_marker,
                if col.name.is_empty() {
                    "<name>"
                } else {
                    &col.name
                },
                if col.data_type.is_empty() {
                    "<type>"
                } else {
                    &col.data_type
                },
                nn_marker,
                ai_marker,
                if let Some(def) = &col.default_value {
                    format!(" = {}", def)
                } else {
                    String::new()
                }
            );

            let style = if is_selected {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(Line::from(vec![Span::styled(text, style)]))
        })
        .collect();

    let column_list = List::new(column_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Columns ({}) - Tab: Next Field | Up/Down: Navigate | +: Add | -: Remove | Space: Toggle ",
                    state.builder.columns.len())),
        )
        .highlight_style(Style::default().bg(Color::DarkGray));

    let mut list_state = ListState::default();
    list_state.select(Some(state.selected_column_index));

    f.render_stateful_widget(column_list, chunks[1], &mut list_state);

    // Show current field being edited
    let field_hint = match state.editing_field {
        ColumnField::TableName => "Editing: Table Name",
        ColumnField::Name => "Editing: Column Name",
        ColumnField::Type => "Editing: Column Type (INTEGER, TEXT, REAL, BLOB, etc.)",
        ColumnField::NotNull => "Toggle: NOT NULL constraint (Space)",
        ColumnField::Default => "Editing: Default Value",
        ColumnField::PrimaryKey => "Toggle: PRIMARY KEY (Space)",
        ColumnField::AutoIncrement => "Toggle: AUTOINCREMENT (Space)",
    };

    // SQL Preview
    let sql_preview = state.builder.generate_sql();
    let preview_widget = Paragraph::new(sql_preview)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" SQL Preview "),
        )
        .style(Style::default().fg(Color::Green));

    f.render_widget(preview_widget, chunks[2]);

    // Help text
    let help_text = format!("{} | F10: Create | ESC: Cancel", field_hint);
    let help_widget = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Yellow))
        .alignment(Alignment::Center);

    f.render_widget(help_widget, chunks[3]);
}

fn draw_delete_table_dialog(f: &mut Frame, state: &crate::dialogs::DeleteTableState) {
    let area = f.area();
    let dialog_width = area.width.min(60);
    let dialog_height = 10;

    let dialog_area = Rect {
        x: (area.width.saturating_sub(dialog_width)) / 2,
        y: (area.height.saturating_sub(dialog_height)) / 2,
        width: dialog_width,
        height: dialog_height,
    };

    f.render_widget(Clear, dialog_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Confirm Delete Table ")
        .border_style(Style::default().fg(Color::Red));

    let text = format!(
        "Are you sure you want to delete table '{}'?\n\nThis action cannot be undone.\n\nPress Enter to confirm, ESC to cancel.",
        state.table_name
    );

    let paragraph = Paragraph::new(text)
        .block(block)
        .style(Style::default().fg(Color::Red))
        .alignment(Alignment::Center);

    f.render_widget(paragraph, dialog_area);
}

fn draw_create_index_dialog(f: &mut Frame, state: &crate::dialogs::CreateIndexState) {
    let area = f.area();
    let dialog_width = area.width.min(60);
    let dialog_height = 15;

    let dialog_area = Rect {
        x: (area.width.saturating_sub(dialog_width)) / 2,
        y: (area.height.saturating_sub(dialog_height)) / 2,
        width: dialog_width,
        height: dialog_height,
    };

    f.render_widget(Clear, dialog_area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Index name
            Constraint::Length(3), // Columns
            Constraint::Length(3), // Unique checkbox
            Constraint::Length(3), // Help
        ])
        .split(dialog_area);

    // Index name
    let name_widget = Paragraph::new(state.index.name.as_str())
        .block(Block::default().borders(Borders::ALL).title(" Index Name "));
    f.render_widget(name_widget, chunks[0]);

    // Columns (comma-separated)
    let columns_text = state.index.columns.join(", ");
    let columns_widget = Paragraph::new(columns_text).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Columns (comma-separated) "),
    );
    f.render_widget(columns_widget, chunks[1]);

    // Unique checkbox
    let unique_text = if state.index.unique {
        "[X] UNIQUE"
    } else {
        "[ ] UNIQUE"
    };
    let unique_widget = Paragraph::new(unique_text).block(Block::default().borders(Borders::ALL));
    f.render_widget(unique_widget, chunks[2]);

    // Help
    let help_text = "Tab: Next Field | Space: Toggle UNIQUE | F10: Create | ESC: Cancel";
    let help_widget = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Yellow))
        .alignment(Alignment::Center);
    f.render_widget(help_widget, chunks[3]);
}

fn draw_export_dialog(f: &mut Frame, state: &crate::dialogs::ExportDialogState) {
    let area = f.area();
    let dialog_width = area.width.min(70);
    let dialog_height = 20;

    let popup_area = Rect {
        x: (area.width.saturating_sub(dialog_width)) / 2,
        y: (area.height.saturating_sub(dialog_height)) / 2,
        width: dialog_width,
        height: dialog_height,
    };

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(" Export Data ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(popup_area);
    f.render_widget(block, popup_area);

    // Split into sections
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Source info
            Constraint::Length(3), // Format
            Constraint::Length(3), // File path
            Constraint::Length(3), // Include schema
            Constraint::Length(3), // Help
        ])
        .split(inner);

    // Source info (read-only)
    let source_text = match &state.source {
        crate::dialogs::ExportSource::CurrentResults => "Source: Current Query Results".to_string(),
        crate::dialogs::ExportSource::CurrentTable(name) => format!("Source: Table '{}'", name),
        crate::dialogs::ExportSource::AllTables => "Source: All Tables".to_string(),
    };
    let source_widget = Paragraph::new(source_text).block(Block::default().borders(Borders::ALL));
    f.render_widget(source_widget, chunks[0]);

    // Format selection
    let format_text = match state.format {
        crate::dialogs::ExportFormat::Csv => "CSV",
        crate::dialogs::ExportFormat::Json => "JSON",
        crate::dialogs::ExportFormat::SqlDump => "SQL Dump",
    };
    let format_widget = Paragraph::new(format_text).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Format (Space to change) ")
            .border_style(
                if state.editing_field == crate::dialogs::ExportField::Format {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                },
            ),
    );
    f.render_widget(format_widget, chunks[1]);

    // File path
    let path_widget = Paragraph::new(state.file_path.as_str()).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" File Path ")
            .border_style(
                if state.editing_field == crate::dialogs::ExportField::FilePath {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                },
            ),
    );
    f.render_widget(path_widget, chunks[2]);

    // Include schema checkbox
    let schema_text = if state.include_schema {
        "[X] Include Schema"
    } else {
        "[ ] Include Schema"
    };
    let schema_widget =
        Paragraph::new(schema_text).block(Block::default().borders(Borders::ALL).border_style(
            if state.editing_field == crate::dialogs::ExportField::IncludeSchema {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            },
        ));
    f.render_widget(schema_widget, chunks[3]);

    // Help
    let help_text = "Tab: Next Field | Space: Toggle | Type: Edit Path | F10: Export | ESC: Cancel";
    let help_widget = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Yellow))
        .alignment(Alignment::Center);
    f.render_widget(help_widget, chunks[4]);
}

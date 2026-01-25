use crate::app::{App, Focus, MainTab};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Row, Table, Tabs},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    // Global Layout: Top (Tabs+Content) | Bottom (Logs)
    let global_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Main Content
            Constraint::Length(8), // Logs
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
            // Just the Table Grid
            draw_results_table(f, app, content_area);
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

    // 3. Logs (Global Bottom)
    draw_logs(f, app, global_chunks[1]);
}

fn draw_query_editor(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let editor_border_style = if app.focus == Focus::Editor {
        Style::default().fg(Color::Green)
    } else {
        Style::default()
    };

    let title = " SQL Query - 'Tab' to Navigate, Ctrl+Enter to Run ";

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

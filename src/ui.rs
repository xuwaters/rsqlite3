use crate::app::{App, Focus, InputMode, MainTab};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Row, Table, Tabs},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    // Global Layout: Sidebar (Left) | Main (Right)
    let global_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20), // Sidebar
            Constraint::Percentage(80), // Main Panel
        ])
        .split(f.area());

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

    f.render_stateful_widget(tables_list, global_chunks[0], &mut state);

    // -- Main Panel Layout --
    // Top: Tabs
    // Middle: Content
    // Bottom: Logs
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Tabs
            Constraint::Min(0),    // Content
            Constraint::Length(7), // Logs
        ])
        .split(global_chunks[1]);

    // 1. Tabs
    let tab_titles = vec![" Data ", " Query "];
    let active_tab_index = match app.active_tab {
        MainTab::Data => 0,
        MainTab::Query => 1,
    };

    let tabs = Tabs::new(tab_titles)
        .block(Block::default().borders(Borders::ALL).title(" Views "))
        .select(active_tab_index)
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );

    f.render_widget(tabs, main_chunks[0]);

    // 2. Content
    let content_area = main_chunks[1];

    match app.active_tab {
        MainTab::Data => {
            // Just the Table Grid
            draw_results_table(f, app, content_area);
        }
        MainTab::Query => {
            // Split: Editor (Top) | Results (Bottom)
            let query_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(10), // Editor
                    Constraint::Min(0),     // Results
                ])
                .split(content_area);

            draw_query_editor(f, app, query_chunks[0]);
            draw_results_table(f, app, query_chunks[1]);
        }
    }

    // 3. Logs
    draw_logs(f, app, main_chunks[2]);
}

fn draw_query_editor(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let is_insert = matches!(app.input_mode, InputMode::Insert);

    let editor_border_style = if app.focus == Focus::Editor {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    };

    let title = if is_insert {
        " SQL Query (Insert) - 'Esc' to Normal, Ctrl+Enter to Run "
    } else {
        " SQL Query (Normal) - 'i' to Edit, Ctrl+Enter to Run "
    };

    app.query_textarea.set_block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(editor_border_style)
            .style(if is_insert {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            }),
    );
    f.render_widget(&app.query_textarea, area);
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
    let status_bg = match app.input_mode {
        InputMode::Normal => Color::Blue,
        InputMode::Insert => Color::Yellow,
    };

    let mode_str = format!(" Mode: {:?} ", app.input_mode);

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
        List::new(log_items).block(Block::default().borders(Borders::ALL).title(Span::styled(
            format!(" Logs | {}", mode_str),
            Style::default().bg(status_bg).fg(Color::Black),
        )));

    f.render_widget(logs_block, area);
}

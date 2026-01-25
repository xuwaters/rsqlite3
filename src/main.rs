mod app;
mod db;
mod dialogs;
mod import_export;
mod table_manager;
mod ui;

use app::App;
use clap::Parser;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use simplelog::*;
use std::{env, error::Error, fs::File, io, path::PathBuf, time::Duration};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the SQLite database file
    #[arg(default_value = "database.sqlite")]
    path: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    // Initialize logging to file
    if env::var("SQLITUI_LOG")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false)
    {
        let log_file = File::create("sqlitui.log")?;
        WriteLogger::init(LevelFilter::Debug, Config::default(), log_file)?;
    }

    log::info!("Starting sqlitui");

    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let mut app = App::new(args.path);
    let res = run_app(&mut terminal, &mut app);

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    log::info!("Shutting down sqlitui");
    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, app))?;

        // 1. Check for DB updates (non-blocking)
        app.on_tick();

        // 2. Poll for input (with timeout to allow tick updates)
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                // Handle Dialog Input first
                if app.active_dialog != dialogs::Dialog::None {
                    match key.code {
                        KeyCode::Esc => {
                            app.close_dialog();
                            continue;
                        }
                        KeyCode::F(10) | KeyCode::Enter => {
                            match &app.active_dialog {
                                dialogs::Dialog::CreateTable(_) => {
                                    app.submit_create_table();
                                }
                                dialogs::Dialog::DeleteTable(_) => {
                                    app.submit_delete_table();
                                }
                                dialogs::Dialog::CreateIndex(_) => {
                                    app.submit_create_index();
                                }
                                dialogs::Dialog::ExportData(_) => {
                                    app.submit_export();
                                }
                                _ => {}
                            }
                            continue;
                        }
                        KeyCode::Tab => {
                            app.handle_dialog_tab();
                            continue;
                        }
                        KeyCode::Up => {
                            app.handle_dialog_navigation_up();
                            continue;
                        }
                        KeyCode::Down => {
                            app.handle_dialog_navigation_down();
                            continue;
                        }
                        KeyCode::Char(' ') => {
                            app.handle_dialog_toggle();
                            continue;
                        }
                        KeyCode::Char('+') => {
                            app.add_column_to_dialog();
                            continue;
                        }
                        KeyCode::Char('-') => {
                            app.remove_column_from_dialog();
                            continue;
                        }
                        KeyCode::Char(c) => {
                            app.handle_create_table_input(c);
                            continue;
                        }
                        KeyCode::Backspace => {
                            app.handle_create_table_backspace();
                            continue;
                        }
                        _ => continue,
                    }
                }

                // Global Shortcuts - Handle Cell Editor first
                if app.focus == app::Focus::CellEditor {
                    match key.code {
                        KeyCode::Enter => {
                            app.save_cell_edit();
                            continue;
                        }
                        KeyCode::Esc => {
                            app.cancel_cell_edit();
                            continue;
                        }
                        _ => {
                            // Forward to cell editor textarea
                            if let Some(editor) = &mut app.cell_editor {
                                editor.input(key);
                            }
                            continue;
                        }
                    }
                }

                // F9: Execute Query
                if key.code == KeyCode::F(9) {
                    app.execute_custom_query();
                    continue;
                }

                // F2: Enter cell edit mode (when in DataGrid)
                if key.code == KeyCode::F(2) && app.focus == app::Focus::DataGrid {
                    app.enter_cell_edit();
                    continue;
                }

                // Ctrl+E: Enter edit mode for selected table
                if key.code == KeyCode::Char('e') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    app.enter_edit_mode_for_table();
                    continue;
                }

                // Ctrl+S: Save/Commit changes
                if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    app.commit_all_changes();
                    continue;
                }

                // Ctrl+R: Rollback changes
                if key.code == KeyCode::Char('r') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    app.rollback_changes();
                    continue;
                }

                // Ctrl+T: Create new table
                if key.code == KeyCode::Char('t') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    app.open_create_table_dialog();
                    continue;
                }

                // Ctrl+D: Delete table (when sidebar focused)
                if key.code == KeyCode::Char('d')
                    && key.modifiers.contains(KeyModifiers::CONTROL)
                    && app.focus == app::Focus::Sidebar
                {
                    app.open_delete_table_dialog();
                    continue;
                }

                // Ctrl+I: Create index
                if key.code == KeyCode::Char('i') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    app.open_create_index_dialog();
                    continue;
                }

                // Ctrl+Shift+E: Export data
                if key.code == KeyCode::Char('E') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    app.open_export_dialog();
                    continue;
                }

                // Tab Navigation
                if key.code == KeyCode::Tab {
                    app.toggle_focus();
                    continue;
                }
                if key.code == KeyCode::BackTab {
                    app.toggle_focus();
                    continue;
                }

                // Exit check (Ctrl+C)
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    app.should_quit = true;
                    continue;
                }

                match app.focus {
                    app::Focus::Editor => {
                        // Log all Enter key presses for debugging
                        if key.code == KeyCode::Enter {
                            log::debug!("Enter key pressed in Editor - modifiers: {:?}, CTRL: {}, SUPER: {}, is_empty: {}",
                                key.modifiers,
                                key.modifiers.contains(KeyModifiers::CONTROL),
                                key.modifiers.contains(KeyModifiers::SUPER),
                                key.modifiers.is_empty());
                        }

                        // Ctrl+Enter or Cmd+Enter to execute query
                        if key.code == KeyCode::Enter
                            && (key.modifiers.contains(KeyModifiers::CONTROL)
                                || key.modifiers.contains(KeyModifiers::SUPER))
                        {
                            log::info!("Executing query via Ctrl+Enter");
                            app.execute_custom_query();
                        } else if key.code == KeyCode::Enter && !key.modifiers.is_empty() {
                            // Ignore other modified Enter keys (don't forward to textarea)
                            // This prevents issues with textarea handling Ctrl+Enter
                            log::debug!("Ignoring modified Enter key (not Ctrl/Super)");
                        } else {
                            // Forward all other keys to textarea
                            if key.code == KeyCode::Enter {
                                log::debug!("Forwarding plain Enter to textarea");
                            }
                            app.editor.input(key);
                        }
                    }
                    app::Focus::DataGrid => match key.code {
                        KeyCode::Char('q') => app.should_quit = true,
                        KeyCode::Down => app.on_down(),
                        KeyCode::Up => app.on_up(),
                        KeyCode::Left => app.on_left(),
                        KeyCode::Right => app.on_right(),
                        KeyCode::Char('e') | KeyCode::F(2) => app.enter_cell_edit(),
                        KeyCode::Insert => app.insert_new_row(),
                        KeyCode::Delete => app.delete_selected_row(),
                        KeyCode::Esc => app.exit_edit_mode(),
                        KeyCode::Char(']') => app.next_tab(),
                        _ => {}
                    },
                    _ => match key.code {
                        KeyCode::Char('q') => {
                            app.should_quit = true;
                        }
                        KeyCode::Down => app.on_down(),
                        KeyCode::Up => app.on_up(),
                        KeyCode::Left => app.on_left(),
                        KeyCode::Right => app.on_right(),
                        KeyCode::Enter => {
                            if app.focus == app::Focus::Sidebar {
                                app.execute_selected_table_query();
                                app.active_tab = app::MainTab::Data;
                                app.focus = app::Focus::Results;
                            } else if app.focus == app::Focus::History {
                                app.load_history_to_editor();
                            }
                        }
                        KeyCode::Char(']') => app.next_tab(),
                        KeyCode::Char('[') => app.prev_tab(),
                        KeyCode::Esc => {
                            if app.editable_data.is_some() {
                                app.exit_edit_mode();
                            }
                        }
                        _ => {}
                    },
                }
            }
        }
    } // Close while loop
    Ok(())
}

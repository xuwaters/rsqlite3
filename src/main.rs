mod app;
mod db;
mod ui;

use app::{App, InputMode};
use clap::Parser;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{error::Error, io, path::PathBuf, time::Duration};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the SQLite database file
    #[arg(default_value = "database.sqlite")]
    path: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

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
                match app.input_mode {
                    InputMode::Normal => {
                        match key.code {
                            KeyCode::Char('q') => app.should_quit = true,
                            KeyCode::Char('i') => {
                                app.focus = app::Focus::Editor;
                                app.input_mode = InputMode::Insert;
                            }
                            KeyCode::Char('e') => {
                                app.focus = app::Focus::Editor;
                                app.input_mode = InputMode::Insert;
                            }
                            KeyCode::Char('j') | KeyCode::Down => {
                                app.on_down();
                            }
                            KeyCode::Char('k') | KeyCode::Up => {
                                app.on_up();
                            }
                            KeyCode::Char('h') | KeyCode::Left => {
                                if key.modifiers.contains(KeyModifiers::SHIFT) {
                                    app.next_tab();
                                } else {
                                    app.on_left();
                                }
                            }
                            KeyCode::Char('l') | KeyCode::Right => {
                                if key.modifiers.contains(KeyModifiers::SHIFT) {
                                    app.next_tab();
                                } else {
                                    app.on_right();
                                }
                            }
                            KeyCode::Tab => {
                                app.toggle_focus();
                            }
                            KeyCode::BackTab => {
                                app.toggle_focus();
                            }
                            // Switch Tabs
                            KeyCode::Char(']') => {
                                app.next_tab();
                            }
                            KeyCode::F(5) | KeyCode::F(9) => {
                                app.execute_custom_query();
                            }
                            KeyCode::Enter => {
                                if key.modifiers.contains(KeyModifiers::CONTROL)
                                    || key.modifiers.contains(KeyModifiers::SUPER)
                                {
                                    app.execute_custom_query();
                                } else if app.focus == app::Focus::Sidebar {
                                    app.execute_selected_table_query();
                                    // Auto-switch to Data tab
                                    app.active_tab = app::MainTab::Data;
                                    app.focus = app::Focus::Results;
                                }
                            }
                            _ => {}
                        }
                    }
                    InputMode::Insert => match key.code {
                        KeyCode::Esc => {
                            app.input_mode = InputMode::Normal;
                        }
                        KeyCode::F(5) | KeyCode::F(9) => {
                            app.execute_custom_query();
                        }
                        KeyCode::Tab => {
                            app.autocomplete();
                        }
                        KeyCode::Enter => {
                            if key.modifiers.contains(KeyModifiers::CONTROL)
                                || key.modifiers.contains(KeyModifiers::SUPER)
                            {
                                app.execute_custom_query();
                            } else {
                                app.query_textarea.input(key);
                            }
                        }
                        _ => {
                            app.query_textarea.input(key);
                        }
                    },
                }
            }
        }
    }
    Ok(())
}

mod app;
mod model;
mod network;
mod ui;

use anyhow::Result;
use app::App;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use model::Page;
use ratatui::prelude::{CrosstermBackend, Terminal};
use std::{io, time::Duration};
use ui::ui;

#[tokio::main]
async fn main() -> Result<()> {
    let mut app = App::new();
    app.refresh(false);
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let result = (|| -> Result<()> {
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        while !app.should_quit {
            app.receive();
            app.tick();
            terminal.draw(|f| ui(f, &app))?;
            if event::poll(Duration::from_millis(16))?
                && let Event::Key(key) = event::read()?
            {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if let Some(input) = &mut app.input {
                    match key.code {
                        KeyCode::Esc => {
                            app.input = None;
                            app.input_for = None;
                            app.input_action = None;
                            app.wizard = None;
                        }
                        KeyCode::Enter => {
                            let value = app.input.take().unwrap_or_default();
                            app.submit_input(value);
                        }
                        KeyCode::Backspace => {
                            input.pop();
                        }
                        KeyCode::Char(c) => input.push(c),
                        _ => {}
                    }
                } else {
                    if app.history_open {
                        if matches!(key.code, KeyCode::Esc | KeyCode::Char('H')) {
                            app.history_open = false;
                        }
                        continue;
                    }
                    if app.help_open {
                        if matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
                            app.help_open = false;
                        }
                        continue;
                    }
                    if app.confirm.is_some() {
                        match key.code {
                            KeyCode::Char('y') | KeyCode::Enter => app.confirm_action(true),
                            KeyCode::Char('n') | KeyCode::Esc => app.confirm_action(false),
                            _ => {}
                        }
                        continue;
                    }
                    match key.code {
                        KeyCode::Char(c) if c == app.key_quit => app.should_quit = true,
                        KeyCode::Tab => {
                            app.page = match app.page {
                                Page::Wifi => Page::Bluetooth,
                                Page::Bluetooth => Page::Vpn,
                                Page::Vpn => Page::Wifi,
                            };
                            app.selected = 0;
                            app.details_scroll = 0;
                            app.refresh(false);
                        }
                        KeyCode::Down | KeyCode::Char('j') => app.move_selection(1),
                        KeyCode::Up | KeyCode::Char('k') => app.move_selection(-1),
                        KeyCode::PageDown => app.scroll_details(5),
                        KeyCode::PageUp => app.scroll_details(-5),
                        KeyCode::Char(c) if c == app.key_refresh => app.refresh(true),
                        KeyCode::Char(c) if c == app.key_filter => {
                            app.input = Some(app.filter.clone());
                            app.input_title = "Filter devices".into();
                            app.input_action = Some('s');
                        }
                        KeyCode::Char(c) if c == app.key_sort => {
                            app.sort_by_name = !app.sort_by_name;
                            if app.sort_by_name {
                                app.networks.sort_by_key(|n| n.name.to_lowercase());
                            } else {
                                app.networks.sort_by(|a, b| {
                                    b.active.cmp(&a.active).then_with(|| {
                                        b.signal
                                            .parse::<u8>()
                                            .unwrap_or(0)
                                            .cmp(&a.signal.parse::<u8>().unwrap_or(0))
                                    })
                                });
                            }
                            app.selected = 0;
                        }
                        KeyCode::Char(c) if c == app.key_connect => app.action('c'),
                        KeyCode::Char(c) if c == app.key_disconnect => app.action('d'),
                        KeyCode::Char(c) if c == app.action_keys["forget"] => app.action('f'),
                        KeyCode::Char(c) if c == app.action_keys["pair"] => app.action('p'),
                        KeyCode::Char(c) if c == app.action_keys["rename"] => app.action('n'),
                        KeyCode::Char(c) if c == app.action_keys["password"] => app.action('w'),
                        KeyCode::Char(c) if c == app.action_keys["secure_profile"] => {
                            app.action('g')
                        }
                        KeyCode::Char(c) if c == app.action_keys["autoconnect"] => app.action('a'),
                        KeyCode::Char(c) if c == app.action_keys["trust"] => app.action('t'),
                        KeyCode::Char(c) if c == app.action_keys["wifi_radio"] => app.action('W'),
                        KeyCode::Char(c) if c == app.action_keys["bluetooth_radio"] => {
                            app.action('B')
                        }
                        KeyCode::Char(c) if c == app.action_keys["airplane"] => app.action('A'),
                        KeyCode::Char(c) if c == app.action_keys["bluetooth_scan"] => {
                            app.action('S')
                        }
                        KeyCode::Char(c) if c == app.action_keys["hidden"] => app.action('h'),
                        KeyCode::Char(c) if c == app.action_keys["history"] => app.action('H'),
                        KeyCode::Char(c) if c == app.action_keys["help"] => app.action('?'),
                        KeyCode::Char(c) if c == app.action_keys["save_profile"] => app.action('P'),
                        KeyCode::Char(c) if c == app.action_keys["hotspot"] => app.action('o'),
                        KeyCode::Char(c) if c == app.action_keys["show_password"] => {
                            app.action('v')
                        }
                        KeyCode::Char(c) if c == app.action_keys["speed_test"] => app.action('e'),
                        KeyCode::Char(c) if c == app.action_keys["copy_address"] => app.action('y'),
                        KeyCode::Char(c) if c == app.action_keys["vpn_add"] => app.action('V'),
                        KeyCode::Char(c) if c == app.action_keys["vpn_import"] => app.action('I'),
                        KeyCode::Char('V') => app.action('V'),
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    })();
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    result
}

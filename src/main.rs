mod app;
mod ui;
mod state;
mod events;

use crate::app::App;
use crate::events::EventHandler;
use crate::ui::ui;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;

fn main() -> io::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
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
    let mut events = EventHandler::new(250);

    app.load_books().unwrap_or_default();
    app.load_state().unwrap_or_default();
    app.update_current_books();

    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Some(event) = events.next()? {
            match event {
                events::Event::Quit => break,
                events::Event::Key(key_event) => app.handle_key_event(key_event),
                events::Event::Mouse(_) => {}
                events::Event::Resize(_, _) => {}
            }
        }

        if app.should_quit {
            break;
        }
    }

    app.save_state()?;
    Ok(())
}

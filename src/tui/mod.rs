// mod.rs: the loop that connects them

use std::io;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};

use crate::search::DuckDuckGoProvider;

mod app;
mod ui;

use app::App;

pub fn run() -> io::Result<()> {
    let provider = DuckDuckGoProvider::new().map_err(|e| io::Error::other(e.to_string()))?;

    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, App::new(provider));
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut DefaultTerminal, mut app: App) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, &mut app))?;

        if app.pending.is_some() {
            app.run_pending();
            continue;
        }

        if let Event::Key(key) = event::read()? {
            app.on_key(key);
        }
    }

    Ok(())
}
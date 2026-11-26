pub mod models;
pub mod services;
pub mod state;
pub mod ui;

use crossterm::event::{self, Event, KeyCode};
use std::io;

fn main() -> io::Result<()> {
    let mut state = state::app::App::default();

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| ui::todo::render(frame, &state))?;

            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    _ => {}
                }
            }
        }
        Ok(())
    })
}

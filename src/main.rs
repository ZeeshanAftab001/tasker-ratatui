pub mod models;
pub mod services;
pub mod state;
pub mod ui;
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    type SharedApp = Rc<RefCell<state::app::App>>;
    ratatui::run(|terminal| {
        loop {
            terminal.draw(ui::todo::render);
        }
    })
}

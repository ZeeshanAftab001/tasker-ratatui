use ratatui::{
    prelude::*,
    widgets::{Block, List, ListDirection, Paragraph},
};

use crate::state::app::App;

pub fn render(frame: &mut Frame, state: &App) {
    let area = frame.area();

    // divide area into header,body,list
    let [header, body, list] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(30),
    ])
    .areas(area);

    // add title in the header
    let title: Paragraph<'_> =
        Paragraph::new(Span::raw("Tasker - The Ultimate Todo App").white().bold())
            .alignment(Alignment::Center)
            .block(Block::bordered());
    frame.render_widget(title, header);

    // add a demo list in list
    let items = ["Item 1", "Item 2", "Item 3"];
    let item_list = List::new(items)
        .block(Block::bordered().title("List"))
        .style(Style::new().white())
        .highlight_style(Style::new().italic())
        .highlight_symbol(">>")
        .repeat_highlight_symbol(true)
        .direction(ListDirection::BottomToTop);
    // render
    frame.render_widget(item_list, list);
}

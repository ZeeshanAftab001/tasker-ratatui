use ratatui::{
    prelude::*,
    widgets::{Block, Paragraph},
};

pub fn render(frame: &mut Frame) {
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
}

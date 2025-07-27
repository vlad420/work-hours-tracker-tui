use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Padding, Paragraph, Widget},
};

pub fn render_job_info_block(buf: &mut Buffer, area: Rect) {
    let instructions = Line::from(vec![
        " [S]".blue().bold(),
        "tart ".gray(),
        "[P]".blue().bold(),
        "ause ".gray(),
    ]);

    let current_session_time_title = Line::from(" 00:00:00 ".cyan().bold());
    let title = Line::from(vec![" Cronometru ".into(), "Activ ".green().bold()]);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .padding(Padding::uniform(2))
        .title(title)
        .title(current_session_time_title.right_aligned())
        .title_bottom(instructions.centered());

    Paragraph::new(vec![
        Line::raw("Project: Proiectul Phoenix"),
        Line::raw("Total time: 01:23:45"),
    ])
    .block(block)
    .render(area, buf);
}

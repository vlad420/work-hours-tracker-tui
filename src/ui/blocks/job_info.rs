use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Padding, Paragraph, Widget},
};

use crate::database::models::Job;

pub fn render_job_info_block(buf: &mut Buffer, area: Rect, job: &Job) {
    let instructions = Line::from(vec![
        " [S]".blue().bold(),
        "tart ".gray(),
        "[P]".blue().bold(),
        "ause ".gray(),
    ]);

    let current_session_time_title = Line::from(" 00:00:00 ".cyan().bold());
    let title = Line::from(vec![" Cronometer ".into(), "Activ ".green().bold()]);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .padding(Padding::uniform(2))
        .title(title)
        .title(current_session_time_title.right_aligned())
        .title_bottom(instructions.centered());

    Paragraph::new(vec![
        Line::raw(format!("Project: {}", job.name)),
        Line::raw(format!(
            "Total time: {:02}:{:02}:{:02}",
            job.duration / 3600,
            (job.duration % 3600) / 60,
            job.duration % 60
        )),
    ])
    .block(block)
    .render(area, buf);
}

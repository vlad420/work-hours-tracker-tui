use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Padding, Paragraph, Widget},
};

use crate::app::App;

pub fn render_job_info_block(buf: &mut Buffer, area: Rect, app: &App) {
    log::trace!("Rendering job info block - area: {:?}, current_job_id: {:?}", area, app.current_job_id);
    let instructions = Line::from(vec![
        " [S]".blue().bold(),
        "tart ".gray(),
        "[P]".blue().bold(),
        "ause ".gray(),
    ]);

    let seconds = app.current_job_session_seconds.unwrap_or(0);
    let current_session_time_title = Line::from(format!(
        " {:02}:{:02}:{:02} ",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    ).cyan().bold());
    let status_text = if app.is_timer_running() {
        "Running ".green().bold()
    } else {
        "Paused ".yellow().bold()
    };
    let title = Line::from(vec![" Timer ".into(), status_text]);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .padding(Padding::uniform(2))
        .title(title)
        .title(current_session_time_title.right_aligned())
        .title_bottom(instructions.centered());

    if let Some(current_job_id) = app.current_job_id {
        
            let job = app.jobs.iter().find(|job| job.id == current_job_id);
            if let Some(job) = job {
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
        } else {
            log::warn!("render_job_info_block - No job found for id {current_job_id}");
            Paragraph::new(vec![Line::raw("No job selected")]).block(block).render(area, buf);
        }
    } else {
        Paragraph::new(vec![Line::raw("No job selected")]).block(block).render(area, buf);
    }
    log::trace!("Job info block rendering complete");
}

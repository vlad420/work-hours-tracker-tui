use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Cell, Padding, Row, StatefulWidget, Table},
};

use crate::database::models::Job;

pub fn render_all_jobs_block(
    buf: &mut Buffer,
    area: Rect,
    state: &mut ratatui::widgets::TableState,
    jobs: &[Job],
) {
    log::trace!("Rendering all jobs block - area: {:?}, job_count: {}", area, jobs.len());
    // let rows = [
    //     Row::new(vec![
    //         Cell::new("1"),
    //         Cell::new("Proiectul Phoenix"),
    //         Cell::new("10:25:00"),
    //         Cell::new("Completed").green(),
    //         Cell::new("Paid").green(),
    //         Cell::new("2025-07-23"),
    //         Cell::new("2025-08-23"),
    //     ]),
    //     Row::new(vec![
    //         Cell::new("2"),
    //         Cell::new("Proiectul Apollo"),
    //         Cell::new("05:15:00"),
    //         Cell::new("Completed").green(),
    //         Cell::new("Pending").yellow(),
    //         Cell::new("2025-07-25"),
    //         Cell::new("2025-08-20"),
    //     ]),
    //     Row::new(vec![
    //         Cell::new("3"),
    //         Cell::new("Proiectul Hermes"),
    //         Cell::new("02:30:00"),
    //         Cell::new("In Progress").yellow(),
    //         Cell::new("Pending").yellow(),
    //         Cell::new("2025-08-01"),
    //         Cell::new("-"),
    //     ]),
    // ];

    let rows = jobs.iter().map(|job| {
        Row::new(vec![
            Cell::new(job.id.to_string()),
            Cell::new(job.name.as_str()),
            Cell::new(format!(
                "{:02}:{:02}:{:02}",
                job.duration / 3600,
                (job.duration % 3600) / 60,
                job.duration % 60
            )),
            Cell::new(match job.status {
                crate::database::models::JobStatus::Completed => "Completed".green(),
                crate::database::models::JobStatus::Running => "In Progress".yellow(),
            }),
            Cell::new(match job.paid_status {
                crate::database::models::PaidStatus::Paid => "Paid".green(),
                crate::database::models::PaidStatus::Pending => "Pending".yellow(),
            }),
        ])
    });

    let widths = [
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(12),
        Constraint::Length(12),
        Constraint::Length(12),
    ];
    let instructions = Line::from(vec![
        " [K]".blue().bold(),
        "Up ".gray(),
        " [J]".blue().bold(),
        "Down ".gray(),
        " [N]".blue().bold(),
        "ew ".gray(),
        " [E]".blue().bold(),
        "dit ".gray(),
        " [D]".blue().bold(),
        "elete ".gray(),
        " [F]".blue().bold(),
        "ilter ".gray(),
    ]);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .padding(Padding::uniform(2))
        .title(" All Jobs ".bold())
        .title_bottom(instructions.centered());

    let table = Table::new(rows, widths)
        .block(block)
        .header(
            Row::new(vec!["No.", "Project", "Duration", "Status", "Paid"])
                .bottom_margin(1)
                .bold(),
        )
        .row_highlight_style(Style::new().cyan());
    table.render(area, buf, state);
    log::trace!("All jobs table rendering complete");
}

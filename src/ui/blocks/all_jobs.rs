use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Cell, Padding, Row, Table, Widget},
};

pub fn render_all_jobs_block(buf: &mut Buffer, area: Rect) {
    let rows = [
        Row::new(vec![
            // "1",
            // "Proiectul Phoenix",
            // "10:25:00",
            // "Completed",
            // "Paid",
            // "2025-07-23",
            // "2025-08-23",
            Cell::new("1"),
            Cell::new("Proiectul Phoenix"),
            Cell::new("10:25:00"),
            Cell::new("Completed").green(),
            Cell::new("Paid").green(),
            Cell::new("2025-07-23"),
            Cell::new("2025-08-23"),
        ]),
        Row::new(vec![
            Cell::new("2"),
            Cell::new("Proiectul Apollo"),
            Cell::new("05:15:00"),
            Cell::new("Completed").green(),
            Cell::new("Pending").yellow(),
            Cell::new("2025-07-25"),
            Cell::new("2025-08-20"),
        ]),
        Row::new(vec![
            Cell::new("3"),
            Cell::new("Proiectul Hermes"),
            Cell::new("02:30:00"),
            Cell::new("In Progress").yellow(),
            Cell::new("Pending").yellow(),
            Cell::new("2025-08-01"),
            Cell::new("-"),
        ]),
    ];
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

    Table::new(rows, widths)
        .block(block)
        .header(
            Row::new(vec!["No.", "Project", "Duration", "Status", "Paid"])
                .bottom_margin(1)
                .bold(),
        )
        .render(area, buf);
}

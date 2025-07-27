use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Padding, Row, Table, Widget},
};

pub fn render_all_jobs_block(buf: &mut Buffer, area: Rect) {
    let rows = [Row::new(vec![
        "1",
        "Proiectul Phoenix",
        "2025-07-23",
        "10:25:00",
        "Completed",
    ])
    .gray()];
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
            Row::new(vec!["Id", "Project", "Created", "Duration", "Status"])
                // To add space between the header and the rest of the rows, specify the margin
                .bottom_margin(1), // .bold(),
        )
        .render(area, buf);
}

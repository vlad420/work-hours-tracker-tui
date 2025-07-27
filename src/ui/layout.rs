use ratatui::layout::{Constraint, Layout, Rect};

#[derive(Debug)]
pub struct AppLayout {
    pub main: Rect,
    pub job: Rect,
    pub all_jobs: Rect,
}

pub fn generate_layout(area: Rect) -> AppLayout {
    let [main_layout] = Layout::vertical([Constraint::Fill(1)])
        .margin(2)
        .areas(area);

    let [_, inner_layout, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Max(75),
        Constraint::Fill(1),
    ])
    .areas(main_layout);

    let [job_layout, _, list_of_jobs_layout] = Layout::vertical([
        Constraint::Length(8),
        Constraint::Length(2),
        Constraint::Fill(1),
    ])
    .margin(2)
    .areas(inner_layout);

    AppLayout {
        main: main_layout,
        job: job_layout,
        all_jobs: list_of_jobs_layout,
    }
}

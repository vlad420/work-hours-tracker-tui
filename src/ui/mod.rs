use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::app::App;

mod blocks;
mod layout;

// Displaying the application
impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let app_layout = layout::generate_layout(area);

        blocks::render_main_block(buf, app_layout.main);
        blocks::render_job_info_block(buf, app_layout.job);
        blocks::render_all_jobs_block(buf, app_layout.all_jobs);
    }
}

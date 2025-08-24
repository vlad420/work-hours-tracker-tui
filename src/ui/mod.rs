use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::app::App;

mod blocks;
mod layout;

// Displaying the application
impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        log::trace!(
            "Rendering UI frame - area: {:?}, mode: {:?}",
            area,
            self.mode()
        );

        let app_layout = layout::generate_layout(area);
        log::trace!(
            "Generated layout: main={:?}, job={:?}, all_jobs={:?}",
            app_layout.main,
            app_layout.job,
            app_layout.all_jobs
        );

        blocks::render_main_block(buf, app_layout.main);
        blocks::render_job_info_block(buf, app_layout.job, &self.jobs[self.selected_job_index]);
        blocks::render_all_jobs_block(buf, app_layout.all_jobs, &mut self.table_state, &self.jobs);

        log::trace!("UI frame rendering complete");
    }
}

mod input_modes;

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
};

use color_eyre::Result;

use crate::database::models::{Job, JobStatus, PaidStatus};

#[derive(Debug, Default)]
pub enum InputMode {
    #[default]
    Normal,
    EditJob,
    FilterJobs,
}
#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    mode: InputMode,
    pub table_state: ratatui::widgets::TableState,
    pub jobs: Vec<Job>,
    pub current_job_id: Option<u64>,
    pub current_job_session_seconds: Option<u64>,
    pub filter_text: String,
    pub edit_buffer: String,
}

impl App {
    /// Get the current input mode
    pub fn mode(&self) -> &InputMode {
        &self.mode
    }

    // Application Main loop
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        log::info!("App::run - Starting application main loop");
        log::debug!("Initial app state: {self:?}");

        // Temporary: populate with some dummy jobs
        self.jobs = vec![
            Job {
                id: 1,
                name: String::from("Proiectul Phoenix"),
                duration: 10 * 3600 + 25 * 60,
                status: JobStatus::Completed,
                paid_status: PaidStatus::Paid,
                created_at: chrono::DateTime::parse_from_rfc3339("2025-07-23T00:00:00Z")
                    .unwrap()
                    .into(),
                ended_at: Some(
                    chrono::DateTime::parse_from_rfc3339("2025-08-23T00:00:00Z")
                        .unwrap()
                        .into(),
                ),
            },
            Job {
                id: 2,
                name: String::from("Proiectul Apollo"),
                duration: 5 * 3600 + 15 * 60,
                status: JobStatus::Completed,
                paid_status: PaidStatus::Pending,
                created_at: chrono::DateTime::parse_from_rfc3339("2025-07-25T00:00:00Z")
                    .unwrap()
                    .into(),
                ended_at: Some(
                    chrono::DateTime::parse_from_rfc3339("2025-08-20T00:00:00Z")
                        .unwrap()
                        .into(),
                ),
            },
            Job {
                id: 3,
                name: String::from("Proiectul Hermes"),
                duration: 2 * 3600 + 30 * 60,
                status: JobStatus::Running,
                paid_status: PaidStatus::Pending,
                created_at: chrono::DateTime::parse_from_rfc3339("2025-08-01T00:00:00Z")
                    .unwrap()
                    .into(),
                ended_at: None,
            },
        ];

        while !self.exit {
            // Draw frame
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;

            // Handle Events (in acest caz doar keyboard events)
            if let Event::Key(key) = event::read()? {
                log::trace!("Received key event: {key:?}");
                self.handle_key(key);
            };
        }

        log::info!("App::run - Exiting main loop");
        Ok(())
    }

    fn quit(&mut self) {
        log::info!("App::quit - User requested application exit");
        self.exit = true;
    }

    fn set_edit_mode(&mut self) {
        log::debug!(
            "App::set_edit_mode - Switching from {:?} to EditJob mode",
            self.mode
        );
        self.mode = InputMode::EditJob;
    }

    fn set_normal_mode(&mut self) {
        log::debug!(
            "App::set_normal_mode - Switching from {:?} to Normal mode",
            self.mode
        );
        self.mode = InputMode::Normal;
    }

    pub fn next(&mut self) {
        let i = match self.table_state.selected() {
            Some(i) if i + 1 < self.jobs.len() => i + 1,
            Some(i) if i == self.jobs.len() - 1 => i,
            _ => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn prev(&mut self) {
        let i = match self.table_state.selected() {
            Some(0) | None => 0,
            Some(i) => i - 1,
        };
        self.table_state.select(Some(i));
    }

    pub fn select_job(&mut self) {
        if let Some(selected) = self.table_state.selected() {
            self.current_job_id = Some(self.jobs[selected].id);
        }
    }

    pub fn exit_selection(&mut self) {
        self.table_state.select(None);
    }

    pub fn delete_job(&mut self) {
        if let Some(selected) = self.table_state.selected() {
            log::info!("App::delete_job - Deleting job at index {selected}");
            let removed_job = self.jobs.remove(selected);
            // Adjust selected job id
            if let Some(current_job_id) = self.current_job_id {
                if current_job_id == removed_job.id {
                    self.current_job_id = None;
                }
            }
            // Adjust table selection
            if self.jobs.is_empty() {
                self.table_state.select(None);
            } else if selected >= self.jobs.len() {
                self.table_state.select(Some(self.jobs.len() - 1));
            } else {
                self.table_state.select(Some(selected));
            }
        } else {
            log::warn!("App::delete_job - No job selected to delete");
        }
    }
}

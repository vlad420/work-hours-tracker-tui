mod input_modes;

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
};

use color_eyre::Result;

use crate::database::models::Job;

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
    jobs: Vec<Job>,
    current_job_id: Option<u64>,
    current_job_session_seconds: Option<u64>,
    selected_job_index: usize,
    filter_text: String,
    edit_buffer: String,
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

        while !self.exit {
            // Draw frame
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;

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
}

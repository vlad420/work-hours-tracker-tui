mod input_modes;

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
};

use color_eyre::Result;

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
}

impl App {
    // Application Main loop
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        while !self.exit {
            // Draw frame
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;

            // Handle Events (in acest caz doar keyboard events)
            if let Event::Key(key) = event::read()? {
                self.handle_key(key);
            };
        }

        Ok(())
    }

    fn quit(&mut self) {
        self.exit = true;
    }

    fn set_edit_mode(&mut self) {
        self.mode = InputMode::EditJob;
    }

    fn set_normal_mode(&mut self) {
        self.mode = InputMode::Normal;
    }
}

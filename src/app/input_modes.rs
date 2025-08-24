use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use super::{App, InputMode};

impl App {
    // Handle Keyboard Events
    pub fn handle_key(&mut self, key: KeyEvent) {
        // Check that the event is a key press event as
        if key.kind != KeyEventKind::Press {
            return;
        }

        log::debug!("Handling key event in {:?} mode: {:?}", self.mode, key.code);

        // In functie de modul de input
        match self.mode {
            InputMode::Normal => match key.code {
                KeyCode::Char('j') => {
                    log::debug!("User pressed 'j' - Select Down (not implemented)");
                    self.next();
                }
                KeyCode::Char('k') => {
                    log::debug!("User pressed 'k' - Select Up (not implemented)");
                    self.prev();
                }
                KeyCode::Enter => {
                    log::debug!("User pressed Enter - Select Job");
                    self.select_job();
                }
                KeyCode::Esc => {
                    log::info!("User pressed Esc in Normal mode - exiting selection");
                    self.exit_selection()
                }
                KeyCode::Char('s') => {
                    log::debug!("User pressed 's' - Start (not implemented)");
                    self.start_job()
                }
                KeyCode::Char('p') => {
                    log::debug!("User pressed 'p' - Pause (not implemented)");
                    self.pause_job()
                }
                KeyCode::Char('n') => {
                    log::debug!("User pressed 'n' - New Job (not implemented)");
                    todo!("New Job")
                }
                KeyCode::Char('d') => {
                    log::debug!("User pressed 'd' - Delete Job (not implemented)");
                    self.delete_job()
                }
                KeyCode::Char('f') => {
                    log::debug!("User pressed 'f' - Filter Jobs (not implemented)");
                    todo!("Filter Jobs")
                }
                KeyCode::Char('q') => {
                    log::info!("User pressed 'q' - Quit application");
                    self.quit()
                }
                KeyCode::Char('e') => {
                    log::info!("User pressed 'e' - Enter edit mode");
                    self.set_edit_mode()
                }
                KeyCode::Char(c) => {
                    log::warn!("User pressed unhandled character '{c}' in Normal mode");
                }
                _ => {
                    log::trace!("User pressed unhandled key: {:?}", key.code);
                }
            },
            InputMode::EditJob => match key.code {
                KeyCode::Esc => {
                    log::info!("User pressed Esc in EditJob mode - returning to Normal mode");
                    self.set_normal_mode()
                }
                KeyCode::Backspace => {
                    log::debug!("User pressed Backspace in EditJob mode (not implemented)");
                    todo!("Delete char")
                }
                KeyCode::Enter => {
                    log::debug!("User pressed Enter in EditJob mode (not implemented)");
                    todo!("Confirm edit")
                }
                KeyCode::Char(c) => {
                    log::debug!("User typed '{c}' in EditJob mode (not implemented)");
                    todo!("Insert char to Job name {c}")
                }
                _ => {
                    log::trace!("User pressed unhandled key in EditJob mode: {:?}", key.code);
                }
            },
            InputMode::FilterJobs => match key.code {
                KeyCode::Char(c) => {
                    log::debug!("User typed '{c}' in FilterJobs mode (not implemented)");
                    todo!("Insert char to Filter Jobs input {c}")
                }
                KeyCode::Backspace => {
                    log::debug!("User pressed Backspace in FilterJobs mode (not implemented)");
                    todo!("Delete char from Filter Jobs input")
                }
                KeyCode::Esc => {
                    log::info!("User pressed Esc in FilterJobs mode - returning to Normal mode");
                    self.set_normal_mode()
                }
                _ => {
                    log::trace!(
                        "User pressed unhandled key in FilterJobs mode: {:?}",
                        key.code
                    );
                }
            },
        };
    }
}

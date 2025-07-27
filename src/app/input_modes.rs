use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use super::{App, InputMode};

impl App {
    // Handle Keyboard Events
    pub fn handle_key(&mut self, key: KeyEvent) {
        // Check that the event is a key press event as
        if key.kind != KeyEventKind::Press {
            return;
        }

        // In functie de modul de input
        match self.mode {
            InputMode::Normal => match key.code {
                KeyCode::Char('j') => todo!("Select Down"),
                KeyCode::Char('k') => todo!("Select Up"),
                KeyCode::Char('?') => todo!("Help menu"),
                KeyCode::Char('s') => todo!("Start"),
                KeyCode::Char('p') => todo!("Pause"),
                KeyCode::Char('n') => todo!("New Job"),
                KeyCode::Char('d') => todo!("Delete Job"),
                KeyCode::Char('f') => todo!("Filter Jobs"),
                KeyCode::Char('q') => self.quit(),
                KeyCode::Char('e') => self.set_edit_mode(),
                _ => (),
            },
            InputMode::EditJob => match key.code {
                KeyCode::Esc => self.set_normal_mode(),
                KeyCode::Backspace => todo!("Delete char"),
                KeyCode::Enter => todo!("Confirm edit"),
                KeyCode::Char(c) => todo!("Insert char to Job name {c}"),
                _ => (),
            },
            InputMode::FilterJobs => match key.code {
                KeyCode::Char(c) => todo!("Insert char to Filter Jobs input {c}"),
                KeyCode::Backspace => todo!("Delete char from Filter Jobs input"),
                KeyCode::Esc => self.set_normal_mode(),
                _ => (),
            },
        };
    }
}

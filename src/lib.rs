use color_eyre::Result;
use ratatui::{
    DefaultTerminal,
    buffer::Buffer,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    layout::Rect,
    widgets::Widget,
};

#[derive(Default)]
pub struct App {
    exit: bool,
}

impl App {
    // Application Main loop
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        while !self.exit {
            // Draw frame
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;

            // Handle Events (in acest caz doar keyboard events)
            if let Event::Key(key) = event::read()? {
                self.handle_key(key);
            };
        }

        Ok(())
    }

    // Handle Keyboard Events
    fn handle_key(&mut self, key: KeyEvent) {
        // Check that the event is a key press event as
        if key.kind != KeyEventKind::Press {
            return;
        }

        // Exit app
        if let KeyCode::Char('q') = key.code {
            self.exit = true;
        }
    }
}

// Displaying the application
impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {}
}

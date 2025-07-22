use color_eyre::Result;
use ratatui::{
    DefaultTerminal,
    buffer::Buffer,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Widget},
};

#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    mode: InputMode,
}

#[derive(Debug, Default)]
enum InputMode {
    #[default]
    Normal,
    EditJob,
    FilterJobs,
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

    // Handle Keyboard Events
    fn handle_key(&mut self, key: KeyEvent) {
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

// Displaying the application
impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [main_layout] = Layout::vertical([Constraint::Fill(1)])
            .margin(2)
            .areas(area);

        App::render_main_layout(buf, main_layout);
    }
}

impl App {
    fn render_main_layout(buf: &mut Buffer, main_layout: Rect) {
        let app_title = Line::from(" Work Hours Tracker ".bold());

        let instructions = Line::from(vec![
            " Help ".into(),
            "<?>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);

        Block::bordered()
            .border_type(BorderType::Rounded)
            .title(app_title.centered())
            .title_bottom(instructions.centered())
            .render(main_layout, buf);
    }
}

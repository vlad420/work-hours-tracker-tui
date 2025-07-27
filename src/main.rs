use color_eyre::Result;
use work_hours_tracker::app::App;

fn main() -> Result<()> {
    color_eyre::install()?;
    // 1. Initialize the terminal
    let terminal = ratatui::init();

    // 2. Run the application in a loop until the user exits the app
    let app_result = App::default().run(terminal);

    // 3. Restore the terminal back to its original state
    ratatui::restore();
    app_result
}

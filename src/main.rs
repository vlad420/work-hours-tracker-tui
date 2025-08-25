use color_eyre::Result;
use work_hours_tracker::{app::App, logging};

fn main() -> Result<()> {
    color_eyre::install()?;

    // Initialize logging system
    logging::init()?;
    log::info!("Application starting up");

    // Clean up old log files (keep last 5)
    if let Err(e) = logging::cleanup_old_logs(5) {
        log::warn!("Failed to cleanup old logs: {e}");
    }

    // 1. Initialize the terminal
    log::debug!("Initializing terminal");
    let terminal = ratatui::init();

    // 2. Run the application in a loop until the user exits the app
    log::info!("Starting main application loop");
    let app_result = match App::new() {
        Ok(app) => app.run(terminal),
        Err(e) => {
            log::error!("Failed to initialize application: {e}");
            ratatui::restore();
            return Err(e);
        }
    };

    // 3. Restore the terminal back to its original state
    log::debug!("Restoring terminal state");
    ratatui::restore();

    match &app_result {
        Ok(_) => log::info!("Application exited successfully"),
        Err(e) => log::error!("Application exited with error: {e}"),
    }

    app_result
}

use chrono::Local;
use color_eyre::Result;
use env_logger::Builder;
use log::LevelFilter;
use std::fs;
use std::io::Write;
use std::path::Path;

/// Initialize the logging system for the TUI application.
///
/// Since this is a TUI app that uses the terminal for display, we need to log to a file
/// instead of stdout/stderr to avoid interfering with the UI.
pub fn init() -> Result<()> {
    // Create logs directory if it doesn't exist
    let log_dir = Path::new("logs");
    if !log_dir.exists() {
        fs::create_dir_all(log_dir)?;
    }

    // Generate timestamped log filename
    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
    let log_file_path = format!("logs/work-hours-tracker_{timestamp}.log");

    // Create and open the log file
    let log_file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file_path)?;

    // Configure the logger
    Builder::new()
        .target(env_logger::Target::Pipe(Box::new(log_file)))
        .filter_level(get_log_level())
        .format(|buf, record| {
            writeln!(
                buf,
                "{} [{}] [{}:{}] - {}",
                Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                record.level(),
                record.file().unwrap_or("unknown"),
                record.line().unwrap_or(0),
                record.args()
            )
        })
        .init();

    log::info!("Logging initialized - writing to: {log_file_path}");
    log::info!("Work Hours Tracker TUI started");

    Ok(())
}

/// Get the log level from environment variable or use default
fn get_log_level() -> LevelFilter {
    match std::env::var("RUST_LOG").as_deref() {
        Ok("trace") => LevelFilter::Trace,
        Ok("debug") => LevelFilter::Debug,
        Ok("info") => LevelFilter::Info,
        Ok("warn") => LevelFilter::Warn,
        Ok("error") => LevelFilter::Error,
        Ok("off") => LevelFilter::Off,
        _ => LevelFilter::Info, // Default level
    }
}

/// Clean up old log files, keeping only the most recent ones
pub fn cleanup_old_logs(keep_count: usize) -> Result<()> {
    let log_dir = Path::new("logs");
    if !log_dir.exists() {
        return Ok(());
    }

    let mut log_files: Vec<_> = fs::read_dir(log_dir)?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension()? == "log"
                && path
                    .file_name()?
                    .to_str()?
                    .starts_with("work-hours-tracker_")
            {
                Some((path, entry.metadata().ok()?.modified().ok()?))
            } else {
                None
            }
        })
        .collect();

    // Sort by modification time (newest first)
    log_files.sort_by(|a, b| b.1.cmp(&a.1));

    // Remove old log files beyond keep_count
    for (path, _) in log_files.into_iter().skip(keep_count) {
        if let Err(e) = fs::remove_file(&path) {
            log::warn!("Failed to remove old log file {path:?}: {e}");
        } else {
            log::info!("Cleaned up old log file: {path:?}");
        }
    }

    Ok(())
}


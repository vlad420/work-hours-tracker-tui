# API Reference

## Module Overview

This document provides comprehensive API documentation for all public interfaces in the work-hours-tracker-tui application.

## Core Application (`src/app/`)

### `App` Struct

The central application state manager coordinating UI, database, and user interaction.

```rust
pub struct App {
    pub exit: bool,
    pub input_mode: InputMode,
    pub selected_job: Option<usize>,
    pub current_job_session_seconds: u64,
    pub current_session_start: Option<DateTime<Utc>>,
    pub accumulated_session_seconds: u64,
    pub jobs: Vec<Job>,
    pub database: Database,
    pub job_filter: String,
}
```

#### Methods

**`App::new() -> Result<Self>`**

- Initializes application with database connection
- Loads existing jobs from persistent storage
- Sets up default state (Normal mode, no selection)
- **Location**: `src/app/mod.rs:26-48`
- **Errors**: Database connection or job loading failures

**`App::run(&mut self, terminal: &mut Terminal<impl Backend>) -> Result<()>`**

- Main application event loop
- Handles UI rendering and event processing
- 250ms polling interval with timer updates
- **Location**: `src/app/mod.rs:76-118`
- **Errors**: Terminal drawing or event handling failures

**`App::handle_key_event(&mut self, key_event: KeyEvent) -> Result<()>`**

- Delegates keyboard events to modal handlers
- Routes based on current InputMode
- **Location**: `src/app/mod.rs:120-128`

#### State Management

**`App::select_job(&mut self, index: usize) -> Result<()>`**

- Sets selected job and loads session state
- Validates index bounds against job vector
- **Location**: `src/app/mod.rs:185-198`

**`App::deselect_job(&mut self) -> Result<()>`**

- Clears selection and saves current session
- Resets timer state to default values
- **Location**: `src/app/mod.rs:200-210`

#### Timer Operations

**`App::start_timer(&mut self) -> Result<()>`**

- Starts or resumes timer for selected job
- Sets current_session_start timestamp
- **Location**: `src/app/mod.rs:212-227`
- **Requirements**: Job must be selected

**`App::pause_timer(&mut self) -> Result<()>`**

- Pauses active timer and persists session
- Accumulates elapsed time to session total
- **Location**: `src/app/mod.rs:229-241`

**`App::update_timer(&mut self)`**

- Updates current session seconds for UI display
- Called every event loop iteration
- **Location**: `src/app/mod.rs:243-259`

#### Session Management

**`App::save_session_to_job(&mut self) -> Result<()>`**

- Persists accumulated time to selected job
- Updates job duration in database
- **Location**: `src/app/mod.rs:261-276`

**`App::load_session_from_job(&mut self)`**

- Restores session state from selected job
- Resets accumulated time and current session
- **Location**: `src/app/mod.rs:278-288`

### `InputMode` Enum

Modal state management for keyboard event handling.

```rust
pub enum InputMode {
    Normal,
    EditJob,
    FilterJobs,
}
```

**Usage**: Determines active keyboard shortcuts and UI behavior.

**Transitions**:

- Normal ↔ EditJob (e key / Esc)
- Normal ↔ FilterJobs (f key / Esc)

## User Interface (`src/ui/`)

### `AppLayout` Struct

Precise layout calculations for responsive TUI design.

```rust
pub struct AppLayout {
    pub main: Rect,
    pub job_info: Rect,
    pub separator: Rect,
    pub all_jobs: Rect,
}
```

**`AppLayout::generate(area: Rect) -> Self`**

- Creates responsive 3-section layout
- 75-character max width with 2-character margins
- Fixed job info height (8 lines), dynamic table area
- **Location**: `src/ui/layout.rs:15-35`

### Widget Implementation

**`impl Widget for &App`**

- Renders complete application interface
- Delegates to block-specific render functions
- **Location**: `src/ui/mod.rs:9-26`

### Block Rendering Functions

**`render_main_block(frame: &mut Frame, area: Rect, app: &App)`**

- Draws application border and title
- Shows current mode and quit instructions
- **Location**: `src/ui/blocks/main_block.rs:6-31`

**`render_job_info_block(frame: &mut Frame, area: Rect, app: &App)`**

- Displays timer, job name, and controls
- Shows current session and total time
- **Location**: `src/ui/blocks/job_info.rs:7-71`

**`render_all_jobs_block(frame: &mut Frame, area: Rect, app: &App)`**

- Renders jobs table with selection highlighting
- Shows job status, duration, and keyboard shortcuts
- **Location**: `src/ui/blocks/all_jobs.rs:7-89`

## Data Layer (`src/database/`)

### `Job` Struct

Core data model for work hour tracking.

```rust
pub struct Job {
    pub id: u32,
    pub name: String,
    pub status: JobStatus,
    pub paid_status: PaidStatus,
    pub created_at: DateTime<Utc>,
    pub duration: u64,
    pub ended_at: Option<DateTime<Utc>>,
}
```

#### Methods

**`Job::new(id: u32, name: String) -> Result<Self, String>`**

- Creates new job with validation
- Sets Running status and current timestamp
- **Location**: `src/database/models.rs:30-44`
- **Validation**: Name cannot be empty

### `JobStatus` Enum

```rust
pub enum JobStatus {
    Running,
    Completed,
}
```

**Serialization**: String-based JSON representation

### `PaidStatus` Enum

```rust
pub enum PaidStatus {
    Pending,
    Paid,
}
```

**Serialization**: String-based JSON representation

### `Database` Struct

JSON-based persistence layer for job management.

```rust
pub struct Database {
    file_path: PathBuf,
    data: JobsData,
}
```

#### Methods

**`Database::new(file_path: PathBuf) -> Result<Self>`**

- Initializes database with file path
- Creates file if doesn't exist, loads if present
- **Location**: `src/database/operations.rs:19-31`

**`Database::create_job(&mut self, name: String) -> Result<Job>`**

- Creates new job with auto-increment ID
- Validates name and persists immediately
- **Location**: `src/database/operations.rs:43-59`

**`Database::get_jobs(&self) -> &Vec<Job>`**

- Returns reference to all jobs
- **Location**: `src/database/operations.rs:61-63`

**`Database::update_job_duration(&mut self, job_id: u32, duration: u64) -> Result<()>`**

- Updates job duration by ID
- Persists changes immediately
- **Location**: `src/database/operations.rs:65-78`

**`Database::delete_job(&mut self, job_id: u32) -> Result<()>`**

- Removes job by ID with validation
- Persists changes immediately
- **Location**: `src/database/operations.rs:80-95`

**`Database::filter_jobs_by_name(&self, filter: &str) -> Vec<Job>`**

- Case-insensitive substring matching
- Returns cloned filtered job vector
- **Location**: `src/database/operations.rs:97-104`

#### Private Methods

**`Database::save_to_file(&self) -> Result<()>`**

- Persists current data to JSON file
- Creates parent directories if needed
- **Location**: `src/database/operations.rs:106-115`

**`Database::load_from_file(&mut self) -> Result<()>`**

- Loads data from existing JSON file
- **Location**: `src/database/operations.rs:117-125`

### `JobsData` Struct

Internal storage format for JSON serialization.

```rust
struct JobsData {
    next_id: u32,
    jobs: Vec<Job>,
}
```

**Purpose**: Manages auto-incrementing IDs and job collection

## Event Handling (`src/app/input_modes.rs`)

### Key Event Handlers

**`handle_normal_mode(app: &mut App, key_event: KeyEvent) -> Result<()>`**

- Handles navigation and action keys in Normal mode
- **Location**: `src/app/input_modes.rs:16-50`

**Keyboard Shortcuts (Normal Mode)**:

- `j` - Next job selection
- `k` - Previous job selection
- `Enter` - Select job
- `Esc` - Deselect job
- `s` - Start timer
- `p` - Pause timer
- `n` - New job (TODO)
- `e` - Edit job (TODO)
- `d` - Delete job
- `f` - Filter jobs (TODO)
- `?` - Help (TODO)
- `q` - Quit application

**`handle_edit_job_mode(app: &mut App, key_event: KeyEvent) -> Result<()>`**

- Text input handling for job editing
- **Location**: `src/app/input_modes.rs:52-87`
- **Status**: Partially implemented (TODO markers present)

**`handle_filter_jobs_mode(app: &mut App, key_event: KeyEvent) -> Result<()>`**

- Text input handling for job filtering
- **Location**: `src/app/input_modes.rs:89-110`
- **Status**: Partially implemented (TODO markers present)

## Infrastructure (`src/logging.rs`)

### Logging Functions

**`init() -> Result<()>`**

- Initializes file-based logging system
- Creates timestamped log file in logs/ directory
- **Location**: `src/logging.rs:13-32`

**`cleanup_old_logs(keep_count: usize) -> Result<()>`**

- Removes old log files, keeping specified count
- Sorts by creation time
- **Location**: `src/logging.rs:34-51`

## Error Handling

### Error Types

All functions return `Result<T>` with `color_eyre::Result` for enhanced error context.

### Common Error Scenarios

- **Database errors**: File I/O, JSON parsing, data validation
- **Terminal errors**: Drawing failures, event handling issues
- **State errors**: Invalid job selection, timer state inconsistency
- **Input errors**: Empty job names, invalid keyboard events

### Error Recovery

- **Graceful degradation**: Errors logged without application crashes
- **State preservation**: Database consistency maintained across errors
- **Resource cleanup**: Terminal restored even on panic conditions

## Usage Examples

### Basic Application Setup

```rust
use color_eyre::Result;
use ratatui::prelude::*;

fn main() -> Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::new()?;
    app.run(&mut terminal)?;
    ratatui::restore();
    Ok(())
}
```

### Job Management

```rust
// Create new job
let job = database.create_job("Client Project".to_string())?;

// Update duration
database.update_job_duration(job.id, 3600)?; // 1 hour

// Filter jobs
let filtered = database.filter_jobs_by_name("client");
```

### Timer Operations

```rust
// Start tracking
app.select_job(0)?;
app.start_timer()?;

// Check elapsed time
app.update_timer();
let current_seconds = app.current_job_session_seconds;

// Pause and save
app.pause_timer()?;
```

## Cross-References

- [Project Structure](PROJECT_STRUCTURE.md) - Overall architecture overview
- [Development Guide](DEVELOPMENT.md) - Setup and contribution guidelines
- [User Manual](USER_MANUAL.md) - End-user interface documentation

## Implementation Notes

### TODO Items

The following API components have partial implementations with `todo!()` markers:

- **New job creation**: `handle_normal_mode` line 44
- **Job editing**: `handle_edit_job_mode` lines 76, 80, 84
- **Job filtering**: `handle_filter_jobs_mode` lines 93, 97
- **Help system**: Mentioned in keyboard shortcuts but not implemented

### Performance Considerations

- **JSON persistence**: Every modification writes entire file
- **Memory usage**: All jobs loaded in memory
- **Event polling**: 250ms interval balances responsiveness and CPU usage
- **UI rendering**: Only redraws on events, not continuous refresh

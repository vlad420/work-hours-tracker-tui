# Project Structure Documentation

## Overview

The work-hours-tracker-tui is a Rust-based Terminal User Interface (TUI) application for tracking work hours. Built with modern Rust patterns and the ratatui framework, it provides an interactive terminal interface for job time management.

## Architecture Diagram

```bash
work-hours-tracker-tui/
├── src/                           # Source code
│   ├── main.rs                    # Application entry point
│   ├── lib.rs                     # Module declarations
│   ├── logging.rs                 # File-based logging system
│   ├── app/                       # Application logic
│   │   ├── mod.rs                 # Core App struct & event loop
│   │   └── input_modes.rs         # Keyboard handling & modal states
│   ├── ui/                        # User interface components
│   │   ├── mod.rs                 # Widget trait implementation
│   │   ├── layout.rs              # Layout calculations
│   │   └── blocks/                # UI block components
│   │       ├── mod.rs             # Block re-exports
│   │       ├── main_block.rs      # Application border & title
│   │       ├── job_info.rs        # Timer display & controls
│   │       └── all_jobs.rs        # Jobs table
│   └── database/                  # Data persistence layer
│       ├── mod.rs                 # Module declarations
│       ├── models.rs              # Data structures
│       └── operations.rs          # CRUD operations
├── docs/                          # Documentation
├── data/                          # Data storage (runtime)
└── logs/                          # Log files (runtime)
```

## Module Responsibilities

### Core Application (`src/app/`)

**`app/mod.rs`** - Central application state management

- App struct with state fields (exit flag, input mode, job selection)
- Main event loop with 250ms polling interval
- Timer management for active job sessions
- Database integration for job persistence

**`app/input_modes.rs`** - Modal keyboard event handling

- InputMode enum: Normal, EditJob, FilterJobs
- State-specific keyboard shortcuts
- Modal transitions and event routing

### User Interface (`src/ui/`)

**`ui/mod.rs`** - Widget rendering coordination

- Widget trait implementation for App
- Orchestrates block rendering pipeline
- Handles layout generation and frame composition

**`ui/layout.rs`** - Precise layout calculations

- AppLayout struct for responsive positioning
- 3-section layout: job info, separator, jobs table
- 75-character max width with centered alignment

**`ui/blocks/`** - Modular UI components

- `main_block.rs`: Application border and title
- `job_info.rs`: Real-time timer and job controls
- `all_jobs.rs`: Dynamic jobs table with selection

### Data Layer (`src/database/`)

**`database/models.rs`** - Data structures and types

- Job struct with comprehensive metadata
- JobStatus and PaidStatus enums
- Validation logic and constructors

**`database/operations.rs`** - JSON-based persistence

- Database struct managing JSON file operations
- Full CRUD operations with error handling
- Auto-incrementing ID management

### Infrastructure

**`main.rs`** - Application lifecycle management

- Terminal initialization with ratatui
- Error handling setup with color-eyre
- Logging initialization and cleanup
- Graceful shutdown and resource cleanup

**`logging.rs`** - Debug and monitoring infrastructure

- File-based logging to avoid TUI interference
- Timestamped log files with automatic cleanup
- Environment variable configuration support

## Data Flow

### Application Startup

1. `main.rs` initializes terminal and logging
2. `App::new()` loads existing jobs from database
3. Event loop begins in `app.run()`

### Event Processing

1. Terminal draws current UI state
2. Events polled with 250ms timeout
3. Keyboard events routed to appropriate handler
4. State updated and UI re-rendered

### Timer Management

1. Active job tracking with session-based persistence
2. Real-time display updates every event loop iteration
3. Automatic saving on pause or job switching
4. Session restoration when resuming jobs

### Data Persistence

1. JSON-based storage in `data/jobs.json`
2. Immediate persistence on all modifications
3. Auto-incrementing job IDs
4. Error handling with graceful degradation

## Key Design Patterns

### State Machine Pattern

- InputMode enum manages modal behavior
- Clean transitions between Normal/EditJob/FilterJobs
- State-specific event handling

### Widget Pattern

- Composable UI components
- Trait-based rendering system
- Modular block architecture

### Repository Pattern

- Database abstraction layer
- Separated models from operations
- Consistent error handling

## Dependencies Overview

| Dependency | Version | Purpose                         |
| ---------- | ------- | ------------------------------- |
| ratatui    | 0.29.0  | Modern TUI framework            |
| crossterm  | 0.29.0  | Cross-platform terminal control |
| color-eyre | 0.6.5   | Enhanced error reporting        |
| chrono     | 0.4     | Date/time handling              |
| serde      | 1.0     | Data serialization              |
| serde_json | 1.0     | JSON persistence backend        |
| env_logger | 0.11    | Logging infrastructure          |
| log        | 0.4     | Logging facade                  |

## Implementation Status

### ✅ Complete Features

- Core TUI event loop and rendering
- Job selection and navigation
- Timer start/pause functionality
- Database CRUD operations
- JSON persistence layer
- Comprehensive logging system

### ⚠️ Partial Implementation

- Job creation (modal UI pending)
- Job editing (text input handling needed)
- Job filtering (search interface needed)

### 📋 Planned Features

- Help system integration
- Enhanced error user feedback
- Configuration file support
- Export functionality

## Cross-References

- [API Documentation](API_REFERENCE.md) - Detailed API reference
- [Development Guide](DEVELOPMENT.md) - Setup and contribution guidelines
- [User Manual](USER_MANUAL.md) - End-user documentation
- [Architecture Decisions](ARCHITECTURE.md) - Design rationale and trade-offs

## Navigation Quick Links

- **Core Logic**: [`src/app/mod.rs:76-118`](../src/app/mod.rs#L76-L118) - Main event loop
- **Keyboard Handling**: [`src/app/input_modes.rs:16-110`](../src/app/input_modes.rs#L16-L110) - Modal system
- **Timer Logic**: [`src/app/mod.rs:261-352`](../src/app/mod.rs#L261-L352) - Session management
- **UI Layout**: [`src/ui/layout.rs:10-35`](../src/ui/layout.rs#L10-L35) - Responsive positioning
- **Database**: [`src/database/operations.rs`](../src/database/operations.rs) - JSON persistence

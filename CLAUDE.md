# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

- `cargo build` - Build the project
- `cargo run` - Run the application
- `cargo check` - Check for compilation errors without building
- `cargo test` - Run tests (if any exist)

## Project Architecture

This is a Rust-based TUI (Terminal User Interface) work hours tracker application built with:

- **ratatui** (0.29.0) - Main TUI framework for rendering widgets and handling layout
- **crossterm** (0.29.0) - Cross-platform terminal manipulation (keyboard events, etc.)
- **color-eyre** (0.6.5) - Error handling and reporting
- Uses Rust **2024 edition**

### Module Structure

The application follows a modular architecture:

```
src/
├── main.rs          - Entry point, terminal initialization
├── lib.rs           - Module declarations only
├── app/
│   ├── mod.rs       - Core App struct and main loop
│   └── input_modes.rs - Input mode enum and keyboard event handling
├── ui/
│   ├── mod.rs       - Widget implementation for App
│   ├── layout.rs    - AppLayout struct and layout generation
│   └── blocks/
│       ├── mod.rs        - Re-exports rendering functions
│       ├── main_block.rs - Outer application border and title
│       ├── job_info.rs   - Current job timer and controls
│       └── all_jobs.rs   - Jobs table (placeholder)
└── database/
    ├── mod.rs       - (placeholder)
    ├── models.rs    - (placeholder)
    └── operations.rs - (placeholder)
```

### Application Flow

The app follows a standard TUI event loop pattern:
1. `main.rs` initializes terminal with `ratatui::init()`
2. Creates `App::default()` and calls `run()` method
3. Main loop in `app/mod.rs`: draw frame → handle keyboard events → repeat
4. Terminal restored with `ratatui::restore()` on exit

### Key Components

**App State Management (src/app/):**
- `App` struct in `mod.rs` manages application state with `exit` flag and `InputMode`
- `InputMode` enum defined in `mod.rs`: `Normal`, `EditJob`, `FilterJobs`
- Event handling logic in `input_modes.rs` with extensive keyboard shortcuts
- Modal state machine: Normal mode for navigation, EditJob/FilterJobs for text input

**UI Rendering (src/ui/):**
- `Widget` trait implemented for `&App` in `ui/mod.rs`
- Three-section layout: job info block (top), separator, jobs table (bottom)
- Centered 75-character-wide main area with 2-character margins
- `AppLayout` struct in `layout.rs` manages precise layout calculations
- Modular block rendering functions in `ui/blocks/`

**Event Handling (src/app/input_modes.rs):**
- Modal keyboard shortcuts based on current input mode
- Normal mode: j/k (navigation), s/p (start/pause), n (new), e (edit), d (delete), f (filter), q (quit)
- Edit/Filter modes: Esc (return to normal), Enter (confirm), character input

### Current Implementation Status

The application has a solid architectural foundation but many features are marked with `todo!()` macros:

**Implemented:**
- Modular project structure
- Basic TUI event loop and terminal management
- Complete UI layout system with `AppLayout` struct
- Input mode switching (Normal ↔ EditJob/FilterJobs)
- Application exit functionality
- Comprehensive keyboard event handling framework

**TODO (marked with todo!() macros):**
- Job selection navigation (j/k keys)
- Start/pause functionality (s/p keys)
- Creating/editing/deleting jobs (n/e/d keys)
- Job filtering (f key)
- Help menu (? key)
- Time tracking logic
- Data persistence layer
- Database models and operations

### Development Notes

- UI components are separated into individual modules for maintainability
- Database layer is structured but not yet implemented
- All keyboard event handling is centralized in `input_modes.rs`
- Widget rendering is modular and can be extended easily
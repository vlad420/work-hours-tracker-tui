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

### Core Structure

- `src/main.rs` - Entry point that initializes terminal and runs the App
- `src/lib.rs` - Contains the main `App` struct and all application logic

### Application Flow

The app follows a standard event loop pattern:
1. Initialize terminal with `ratatui::init()`
2. Run main loop: draw frame → handle keyboard events → repeat
3. Restore terminal with `ratatui::restore()`

### Key Components

**App State Management:**
- `App` struct manages application state with `exit` flag and `InputMode` enum
- Three input modes: `Normal`, `EditJob`, `FilterJobs`

**UI Layout (src/lib.rs:94-118):**
- Three-section layout: job info block (top), separator, jobs table (bottom)
- Centered 75-character-wide main area with 2-character margins

**Event Handling (src/lib.rs:43-78):**
- Modal keyboard shortcuts based on current input mode
- Normal mode: j/k (navigation), s/p (start/pause), n (new), e (edit), d (delete), f (filter), q (quit)
- Edit/Filter modes: Esc (return to normal), Enter (confirm), character input

**UI Rendering:**
- `render_main_block()` - Outer border with title and quit instructions
- `render_job_info_block()` - Current job timer and start/pause controls
- `render_table()` - Jobs list with navigation instructions

### Current Implementation Status

Many features are marked with `todo!()` macros and need implementation:
- Job selection navigation
- Start/pause functionality  
- Creating/editing/deleting jobs
- Job filtering
- Time tracking logic
- Data persistence

The UI structure and event handling framework is in place, but core work tracking functionality needs to be implemented.
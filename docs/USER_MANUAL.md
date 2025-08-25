# User Manual

## Introduction

Work Hours Tracker TUI is a terminal-based application for tracking time spent on different work projects. It provides an intuitive interface for managing jobs, timing work sessions, and organizing your productivity data.

## Quick Start

### Installation and First Run

```bash
# Navigate to the project directory
cd work-hours-tracker-tui

# Run the application
cargo run

# Or run with debug logging (for troubleshooting)
RUST_LOG=debug cargo run
```

### First Time Setup

When you first run the application:

1. The interface will show an empty jobs list
2. Create your first job using the `n` key (new job feature)
3. Use navigation keys to select jobs
4. Start timing your work with the `s` key

## Interface Overview

The application interface is divided into three main sections:

```bash
┌─────────────────────────────────────┐
│           App Title & Status        │
├─────────────────────────────────────┤
│                                     │
│         Job Timer & Controls        │
│     (Current job information)       │
│                                     │
├─────────────────────────────────────┤
│                                     │
│           All Jobs Table            │
│        (List of all jobs)           │
│                                     │
└─────────────────────────────────────┘
```

### Top Section: Application Status

- Shows application title and current input mode
- Displays quit instructions and current mode indicator
- Author information and version details

### Middle Section: Job Timer & Controls

- **Current Job**: Shows selected job name or "No job selected"
- **Session Time**: Real-time display of current work session
- **Total Time**: Cumulative time spent on the selected job
- **Timer Status**: Indicates if timer is running or paused
- **Controls**: Shows available keyboard shortcuts for timer control

### Bottom Section: Jobs Table

- **Job List**: All created jobs with status indicators
- **Selection**: Highlighted row shows currently selected job
- **Job Information**: Name, status (Running/Completed), total duration
- **Navigation**: Use j/k keys to move between jobs

## Keyboard Controls

### Navigation Mode (Normal)

**Job Selection:**

- `j` - Move selection down (next job)
- `k` - Move selection up (previous job)
- `Enter` - Select highlighted job for timing
- `Esc` - Deselect current job

**Timer Controls:**

- `s` - Start timer for selected job
- `p` - Pause timer and save session

**Job Management:**

- `n` - Create new job _(coming soon)_
- `e` - Edit selected job name _(coming soon)_
- `d` - Delete selected job
- `f` - Filter/search jobs _(coming soon)_

**Application:**

- `?` - Show help _(coming soon)_
- `q` - Quit application

### Edit Job Mode _(In Development)_

When creating or editing a job:

- **Text input**: Type job name
- **Backspace**: Delete characters
- **Enter**: Confirm and save changes
- **Esc**: Cancel and return to normal mode

### Filter Jobs Mode _(In Development)_

When filtering the job list:

- **Text input**: Type search terms
- **Backspace**: Delete search characters
- **Enter**: Apply filter
- **Esc**: Clear filter and return to normal mode

## Core Workflows

### Creating and Managing Jobs

1. **Create New Job**: Press `n` to enter job creation mode
2. **Name Your Job**: Type a descriptive name for your project
3. **Confirm**: Press `Enter` to save the job
4. **Navigate**: Use `j`/`k` keys to select from your job list

### Time Tracking Workflow

1. **Select Job**: Navigate to desired job and press `Enter`
2. **Start Timer**: Press `s` to begin tracking time
3. **Work**: The timer runs automatically, displaying elapsed time
4. **Pause**: Press `p` to pause and save your session
5. **Resume**: Press `s` again to continue timing the same job
6. **Switch Jobs**: Select different job; current session saves automatically

### Job Organization

**Job Status:**

- **Running**: Active jobs you're currently working on
- **Completed**: Finished projects (manual status change)

**Job Information:**

- **Created Date**: When the job was first created
- **Duration**: Total accumulated time across all sessions
- **Last Updated**: When time was last recorded for this job

## Features and Capabilities

### ✅ Available Features

**Core Time Tracking:**

- Real-time timer with second precision
- Session-based time recording
- Automatic session persistence on pause/switch
- Multiple concurrent job support

**Job Management:**

- Job creation with name validation
- Job deletion with confirmation
- Job selection and navigation
- Persistent data storage

**User Interface:**

- Responsive terminal layout (works with window resizing)
- Clean, organized visual presentation
- Real-time updates and feedback
- Modal keyboard shortcuts

**Data Management:**

- JSON-based data storage
- Automatic backup on every change
- Data integrity validation
- Cross-session persistence

### 🚧 Upcoming Features

**Enhanced Job Management:**

- Job name editing
- Job status management (mark as completed)
- Job search and filtering
- Bulk job operations

**Improved User Experience:**

- Interactive help system
- Enhanced error feedback
- Customizable settings
- Better visual indicators

**Advanced Features:**

- Job export (CSV, JSON formats)
- Time reporting and analytics
- Project categories/tags
- Time goals and targets

## Data Storage

### File Locations

**Data Storage:**

- Jobs data: `data/jobs.json`
- Application creates directories automatically

**Log Files:**

- Location: `logs/` directory
- Format: `work-hours-tracker-YYYY-MM-DD-HH-MM-SS.log`
- Automatic cleanup keeps recent 5 log files

### Data Format

Jobs are stored in JSON format with the following structure:

```json
{
  "next_id": 3,
  "jobs": [
    {
      "id": 1,
      "name": "Client Project A",
      "status": "Running",
      "paid_status": "Pending",
      "created_at": "2025-08-25T10:30:00Z",
      "duration": 7200,
      "ended_at": null
    }
  ]
}
```

### Backup and Recovery

**Manual Backup:**

```bash
# Backup your data
cp data/jobs.json backup-$(date +%Y-%m-%d).json

# Restore from backup
cp backup-2025-08-25.json data/jobs.json
```

**Data Recovery:**

- If data file is corrupted, application creates new empty database
- Check log files in `logs/` directory for error details
- Previous sessions preserved in JSON format for manual recovery

## Troubleshooting

### Common Issues

**Application Won't Start:**

- Ensure Rust is properly installed (`cargo --version`)
- Check terminal has sufficient size (minimum 75 characters wide)
- Verify file permissions for data directory creation

**Timer Not Working:**

- Ensure a job is selected (highlighted in jobs table)
- Check that job selection succeeded (shows in timer section)
- Review log files for error messages

**Jobs Not Saving:**

- Verify write permissions in application directory
- Check disk space availability
- Examine data/jobs.json for corruption

**Display Issues:**

- Ensure terminal supports Unicode characters
- Try different terminal application if layout appears broken
- Resize terminal window if content appears cut off

### Debug Information

**Enable Verbose Logging:**

```bash
RUST_LOG=debug cargo run
```

**Log File Analysis:**

- Check latest log file in `logs/` directory
- Look for ERROR or WARN level messages
- Note timestamps of issues for correlation

**Terminal Compatibility:**

- Recommended: Terminal.app, iTerm2, Windows Terminal
- Ensure Unicode and color support enabled
- Modern terminals generally work without configuration

### Getting Help

**Self-Diagnostics:**

1. Check log files for error messages
2. Verify data file integrity (`data/jobs.json`)
3. Test with fresh data directory
4. Try different terminal application

**Common Solutions:**

- **Performance issues**: Reduce terminal size or job count
- **Display problems**: Update terminal or try different application
- **Data corruption**: Restore from backup or start fresh
- **Keyboard issues**: Check terminal key mapping settings

## Tips and Best Practices

### Efficient Time Tracking

**Job Organization:**

- Use descriptive job names (e.g., "Client A - Website Redesign")
- Create separate jobs for different project phases
- Delete obsolete jobs to keep list manageable

**Session Management:**

- Pause timer when taking breaks
- Switch jobs for different tasks/projects
- Review daily totals for accuracy

**Data Management:**

- Regular data backups for important projects
- Monitor log files for any issues
- Keep job list organized and up-to-date

### Productivity Tips

**Workflow Optimization:**

- Select job before starting work sessions
- Use consistent job naming conventions
- Pause timer during interruptions for accurate tracking

**Time Analysis:**

- Review job durations regularly
- Track different types of work separately
- Use job names to categorize work types

## Keyboard Reference Quick Card

```bash
╭─────────────────────────────────────╮
│            NAVIGATION               │
├─────────────────────────────────────┤
│  j/k     Navigate job list          │
│  Enter   Select job                 │
│  Esc     Deselect job               │
├─────────────────────────────────────┤
│             TIMER                   │
├─────────────────────────────────────┤
│  s       Start timer                │
│  p       Pause timer                │
├─────────────────────────────────────┤
│         JOB MANAGEMENT              │
├─────────────────────────────────────┤
│  n       New job (coming soon)      │
│  e       Edit job (coming soon)     │
│  d       Delete job                 │
│  f       Filter jobs (coming soon)  │
├─────────────────────────────────────┤
│           APPLICATION               │
├─────────────────────────────────────┤
│  ?       Help (coming soon)         │
│  q       Quit                       │
╰─────────────────────────────────────╯
```

## Cross-References

- [Project Structure](PROJECT_STRUCTURE.md) - Technical architecture overview
- [API Reference](API_REFERENCE.md) - Developer API documentation
- [Development Guide](DEVELOPMENT.md) - Contributing and setup guide

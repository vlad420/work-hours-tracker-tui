# Development Guide

## Getting Started

### Prerequisites

- **Rust**: Version 1.75+ (2024 Edition support required)
- **Git**: For version control
- **Terminal**: Modern terminal with Unicode support recommended

### Initial Setup

```bash
# Clone repository
git clone <repository-url>
cd work-hours-tracker-tui

# Build project
cargo build

# Run application
cargo run

# Run with logging (recommended for development)
RUST_LOG=debug cargo run
```

### Development Environment

**Recommended Tools:**

- **IDE**: VS Code with rust-analyzer extension
- **Terminal**: Terminal.app, iTerm2, or Windows Terminal
- **Git client**: Command line or preferred GUI tool

**Cargo Commands:**

```bash
cargo check     # Fast compilation check
cargo test      # Run unit tests (when added)
cargo clippy    # Linting and suggestions
cargo fmt       # Code formatting
```

## Project Architecture

### Module Organization

```bash
src/
├── main.rs              # Entry point - keep minimal
├── lib.rs               # Module declarations only
├── logging.rs           # Infrastructure code
├── app/                 # Business logic layer
├── ui/                  # Presentation layer
└── database/            # Data access layer
```

**Layer Responsibilities:**

- **main.rs**: Application lifecycle only (init/cleanup)
- **app/**: State management, event handling, business logic
- **ui/**: Widget rendering, layout calculations, visual presentation
- **database/**: Data models, persistence, CRUD operations

### Code Organization Patterns

**Separation of Concerns:**

- Keep UI logic separate from business logic
- Database operations isolated from presentation
- Event handling centralized in app layer

**File Naming Conventions:**

- `mod.rs`: Module coordination and public interface
- Descriptive names: `input_modes.rs`, `operations.rs`
- Block-specific files in `ui/blocks/`

## Development Workflow

### Feature Development Process

1. **Plan**: Identify which modules need changes
2. **Branch**: Create feature branch from main
3. **Implement**: Make changes following patterns
4. **Test**: Manual testing (unit tests when available)
5. **Document**: Update relevant documentation
6. **Review**: Self-review and code cleanup

### Adding New Features

**New Job Operations:**

1. Add method to `Database` struct in `database/operations.rs`
2. Update `App` struct with UI state in `app/mod.rs`
3. Add keyboard handling in `app/input_modes.rs`
4. Create/update UI blocks in `ui/blocks/`

**New UI Components:**

1. Create new block file in `ui/blocks/`
2. Add render function with `Frame`, `Rect`, `&App` parameters
3. Update `ui/blocks/mod.rs` exports
4. Integrate in `ui/mod.rs` widget implementation

### Code Style Guidelines

**Rust Best Practices:**

```rust
// Use descriptive variable names
let selected_job_index = app.selected_job;

// Prefer explicit error handling
let job = database.create_job(name)?;

// Use type hints for clarity
let duration: u64 = calculate_elapsed_seconds();

// Document public APIs
/// Creates new job with validation
pub fn create_job(&mut self, name: String) -> Result<Job> {
```

**Project-Specific Patterns:**

- Use `color_eyre::Result` for all fallible functions
- Log important operations with context
- Follow existing naming patterns in each module
- Keep functions focused on single responsibility

## Current Implementation Status

### ✅ Completed Components

**Core Infrastructure:**

- Terminal lifecycle management
- Event loop with 250ms polling
- Logging system with file-based output
- Error handling with color-eyre

**Database Layer:**

- JSON-based persistence
- Full CRUD operations
- Auto-incrementing IDs
- Data validation

**UI System:**

- Responsive 3-section layout
- Job selection and navigation
- Real-time timer display
- Modal state management

### ⚠️ Partial Implementation (TODO items)

**Input Handling (src/app/input_modes.rs):**

```rust
// Line 44: New job creation
todo!("Implement job creation modal");

// Line 52: Job filtering
todo!("Implement filter input handling");

// Lines 76, 80, 84: Edit job mode
todo!("Handle character input and deletion");

// Lines 93, 97: Filter jobs mode
todo!("Handle filter text input");
```

**Missing Features:**

- Job editing user interface
- Job creation modal dialog
- Search/filter functionality
- Help system integration

### 🎯 Development Priorities

**High Priority (Ready for Implementation):**

1. **Job Creation Modal** - UI infrastructure exists
2. **Text Input Handling** - Framework in place
3. **Job Editing** - Database operations ready

**Medium Priority (Requires Planning):**

1. **Help System** - Design modal layout
2. **Configuration** - Define settings structure
3. **Export Features** - Choose output formats

## Testing Strategy

### Current Testing Status

- **Unit Tests**: None currently present
- **Integration Tests**: Manual testing only
- **End-to-End**: Manual application testing

### Recommended Testing Additions

**Unit Tests (Future):**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_job_creation_validation() {
        let result = Job::new(1, "".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_timer_calculation() {
        // Test session time calculations
    }
}
```

**Integration Testing:**

- Database operations with temporary files
- Event handling with mock keyboard events
- UI rendering with test terminals

### Manual Testing Checklist

**Core Functionality:**

- [ ] Application starts without errors
- [ ] Jobs load from existing database
- [ ] Job selection works (j/k keys)
- [ ] Timer start/pause functions
- [ ] Job deletion removes from list
- [ ] Application exits gracefully (q key)

**Error Handling:**

- [ ] Invalid file permissions handled
- [ ] Corrupted JSON file recovery
- [ ] Terminal resize handled
- [ ] Keyboard event errors logged

## Debugging and Troubleshooting

### Logging Configuration

**Enable Debug Logging:**

```bash
RUST_LOG=debug cargo run
```

**Log File Location:**

```bash
logs/work-hours-tracker-YYYY-MM-DD-HH-MM-SS.log
```

**Common Log Patterns:**

- App lifecycle events
- Database operations
- User input events
- Error conditions with context

### Common Issues

**Build Errors:**

- **Missing dependencies**: Run `cargo update`
- **Rust version**: Ensure 2024 edition support
- **Platform issues**: Check crossterm compatibility

**Runtime Issues:**

- **Terminal errors**: Check terminal Unicode support
- **File permissions**: Verify write access to data/ directory
- **JSON corruption**: Check data/jobs.json syntax

**Development Issues:**

- **Hot reload**: Use `cargo watch -x run` for auto-rebuild
- **Memory usage**: Monitor with tools if performance concerns
- **Terminal state**: Force restore with Ctrl+C if needed

### Debug Tools

**Cargo Development:**

```bash
cargo watch -x check      # Continuous compilation checking
cargo expand              # Macro expansion debugging
cargo tree                # Dependency tree visualization
cargo audit               # Security vulnerability scanning
```

**Code Quality:**

```bash
cargo clippy -- -D warnings    # Strict linting
cargo fmt --check              # Format verification
cargo doc --open               # Documentation generation
```

## Contributing Guidelines

### Code Review Checklist

**Functionality:**

- [ ] Feature works as specified
- [ ] Error handling appropriate
- [ ] No regression in existing features
- [ ] Logging added for significant operations

**Code Quality:**

- [ ] Follows existing patterns and conventions
- [ ] Appropriate separation of concerns
- [ ] No unwrap() calls without justification
- [ ] Documentation updated if API changes

**Testing:**

- [ ] Manual testing completed
- [ ] Edge cases considered
- [ ] Error conditions tested

### Commit Message Format

```bash
type(scope): brief description

Detailed explanation of changes made and reasoning.

- Specific change 1
- Specific change 2

Addresses: #issue-number (if applicable)
```

**Types**: feat, fix, docs, style, refactor, test, chore

### Pull Request Process

1. **Branch naming**: `feature/description` or `fix/description`
2. **Commit history**: Clean, logical commits
3. **Documentation**: Update relevant docs
4. **Testing**: Manual verification completed
5. **Review**: Self-review before requesting review

## Architecture Decisions

### Design Rationale

**TUI Framework Choice (ratatui):**

- Modern, actively maintained
- Good performance and flexibility
- Strong ecosystem support
- Clean API design

**JSON Storage:**

- Human-readable format
- Simple backup/restoration
- No external dependencies
- Sufficient for expected data volume

**Modal Event Handling:**

- Clear state management
- Extensible for new modes
- Intuitive user experience
- Centralized keyboard routing

### Trade-offs Made

**Performance vs. Simplicity:**

- JSON file rewrite on every change (simple, sufficient scale)
- Full job list in memory (fast access, limited by memory)
- 250ms polling (balanced responsiveness/CPU usage)

**Features vs. Complexity:**

- File-based logging instead of TUI integration
- Single-file database instead of SQLite
- Modal input instead of inline editing

### Future Considerations

**Scalability Improvements:**

- SQLite backend for large datasets
- Incremental JSON writing
- Background persistence
- Pagination for job lists

**User Experience:**

- Configuration file support
- Themes and customization
- Export/import functionality
- Better error user feedback

## Cross-References

- [Project Structure](PROJECT_STRUCTURE.md) - Architecture overview
- [API Reference](API_REFERENCE.md) - Detailed API documentation
- [User Manual](USER_MANUAL.md) - End-user interface guide

# xtask

A collection of developer automation tasks for the workspace, providing a convenient CLI interface for common development operations.

## Overview

`xtask` is a development task automation tool that helps maintain code quality and consistency across the project. It provides a unified interface for running various development tasks like formatting, linting, testing, building, and dependency management.

## Installation

This crate is not published to crates.io and is intended for internal development use only.

## Usage

Run tasks using one of the following methods:

```bash
# Using cargo xtask
cargo xtask <command>

# Using cargo run
cargo run -p xtask -- <command>
```

## Available Commands

### Code Quality

- **`fmt`** - Format all code in the workspace using `cargo fmt`
- **`lint`** - Run Clippy linter on all workspace members
- **`check`** - Check that code compiles without producing an executable
- **`test`** - Run all tests in the workspace

### Building

- **`build`** - Build all workspace members
  - `--release` - Build in release mode
- **`clean`** - Clean build artifacts

### Development Workflow

- **`pre-commit`** - Run all checks before committing (format, lint, test, etc.)
- **`install-hooks`** - Install git hooks for automatic pre-commit checks

### Dependency Management

- **`deps-budget`** - Count unique dependencies (excluding dev dependencies)
  - `--update` - Update the baseline to the current count
- **`audit`** - Audit dependencies for security vulnerabilities
- **`update`** - Update dependencies
  - `--breaking` - Update all dependencies including incompatible versions
  - `--dry-run` - See what would be updated without making changes

## Examples

```bash
# Format and lint code
cargo xtask fmt
cargo xtask lint

# Run all pre-commit checks
cargo xtask pre-commit

# Build in release mode
cargo xtask build --release

# Check for dependency vulnerabilities
cargo xtask audit

# Update dependencies (dry run)
cargo xtask update --dry-run
```

## Git Hook Setup

To automatically run pre-commit checks before every commit:

```bash
# Install using xtask command (recommended)
cargo xtask install-hooks

# Or manually install
echo '#!/bin/sh
cargo xtask pre-commit || exit 1' > .git/hooks/pre-commit
chmod +x .git/hooks/pre-commit
```

Once installed, `cargo xtask pre-commit` will run automatically before each commit. To bypass (not recommended): `git commit --no-verify`

## Implementation

The xtask pattern is a common Rust idiom for workspace task automation. This implementation uses:

- **clap** for command-line argument parsing
- **xshell** for executing shell commands
- **anyhow** for error handling

All commands automatically change to the workspace root directory before execution, ensuring consistent behavior regardless of where they're invoked from.

## Adding New Commands

### Simple Command

1. Add to `Commands` enum in [src/main.rs](src/main.rs):
```rust
/// Your command description
#[command(about = "Brief help text")]
YourCommand {
    #[arg(long)]
    some_flag: bool,
}
```

2. Implement in [src/cmds/core.rs](src/cmds/core.rs):
```rust
pub fn your_command(sh: &Shell, some_flag: bool) -> Result<()> {
    // Implementation
}
```

3. Add to main() match:
```rust
Commands::YourCommand { some_flag } => your_command(&sh, some_flag)?,
```

### Subcommand Groups

For related commands like `cargo xtask db migrate`:

1. Create subcommand enum:
```rust
#[derive(Subcommand)]
enum DbCommands {
    Migrate { #[arg(long)] dry_run: bool },
    Seed { #[arg(long)] production: bool },
    Reset { #[arg(long)] force: bool },
}
```

2. Add to main `Commands`:
```rust
Db {
    #[command(subcommand)]
    command: DbCommands,
}
```

3. Handle in match:
```rust
Commands::Db { command } => match command {
    DbCommands::Migrate { dry_run } => db::migrate(&sh, dry_run)?,
    DbCommands::Seed { production } => db::seed(&sh, production)?,
    DbCommands::Reset { force } => db::reset(&sh, force)?,
}
```


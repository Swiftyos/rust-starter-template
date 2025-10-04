

Welcome! This guide helps you contribute by following Rust's "pit of success" principles. By adhering to these patterns, you'll naturally write code that is correct, efficient, and maintainable.

## Table of Contents

- [Getting Started](#getting-started)
- [Project Structure](#project-structure)
- [Code Standards](#code-standards)
- [Error Handling](#error-handling)
- [Testing](#testing)
- [Documentation](#documentation)
- [Submitting Changes](#submitting-changes)

## Getting Started

### Prerequisites

- Rust stable toolchain (run `rustup update stable`)
- Clippy and rustfmt (`rustup component add clippy rustfmt`)

### Setup
```bash
# Clone the repository
git clone repo_url
cd repo_name

# Build all crates
cargo build

# Run tests
cargo test

# Check code quality
cargo fmt --check
cargo clippy -- -D warnings
```

## Project Structure

This project uses a flat workspace structure:

```
Repo/
├── Cargo.toml          # Workspace root with shared dependencies
├── ARCHITECTURE.md     # High-level design and boundaries
├── crates/
│   ├── app/           # Main app
│   └── xtask/         # Build automation
```

### Workspace Dependencies

All dependencies are managed at the workspace level in the root `Cargo.toml`. When adding dependencies:

1. Add them to `[workspace.dependencies]` in the appropriate section
2. Reference them in crate `Cargo.toml` files as `dep = { workspace = true }`

## Code Standards

### Idiomatic Rust Patterns

#### 1. Keep It Simple and Clear

Write code for humans to read. Prefer straightforward solutions over clever hacks.

```rust
// Good: Clear and simple
pub fn parse_config(path: &Path) -> Result<Config, Error> {
    let content = fs::read_to_string(path)?;
    toml::from_str(&content).map_err(Into::into)
}

// Avoid: Clever but unclear
pub fn parse_config(p: &Path) -> Result<Config, Error> {
    Ok(toml::from_str(&fs::read_to_string(p)?)?)
}
```

#### 2. Make Invalid States Unrepresentable

Use Rust's type system to prevent logic errors:

```rust
// Good: Connection states are explicit
pub enum Connection {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { socket: TcpStream },
}

// Avoid: Boolean flags
pub struct Connection {
    is_connected: bool,
    is_connecting: bool,
    socket: Option<TcpStream>,
}
```

#### 3. Prefer Borrowing Over Owning

In function signatures, accept borrowed types for flexibility:

```rust
// Good: Accepts both &str and String
pub fn validate_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 50
}

// Avoid: Forces String ownership
pub fn validate_name(name: String) -> bool {
    !name.is_empty() && name.len() <= 50
}
```

#### 4. Use Iterators and Functional Patterns

```rust
// Good: Iterator chain
let processed: Vec<_> = items
    .iter()
    .filter(|item| item.is_valid())
    .map(|item| item.process())
    .collect();

// Avoid: Manual loop
let mut processed = Vec::new();
for item in &items {
    if item.is_valid() {
        processed.push(item.process());
    }
}
```

#### 5. Temporary Mutability Pattern

Limit mutation scope:

```rust
// Good: Mutation is contained
let data = {
    let mut temp = get_data();
    temp.sort();
    temp
};

// Or shadow to make immutable
let mut data = get_data();
data.sort();
let data = data; // Now immutable
```

### Running Code Quality Checks

Before submitting code:

```bash
# Format code
cargo fmt

# Check for common mistakes
cargo clippy -- -D warnings

# Run all tests
cargo test
```

## Error Handling

### Use Result for Recoverable Errors

```rust
// Good: Explicit error handling
pub fn read_config(path: &Path) -> Result<Config, ConfigError> {
    let content = fs::read_to_string(path)
        .map_err(|e| ConfigError::Io(e))?;
    
    toml::from_str(&content)
        .map_err(|e| ConfigError::Parse(e))
}

// Avoid: Panic on recoverable errors
pub fn read_config(path: &Path) -> Config {
    let content = fs::read_to_string(path).unwrap();
    toml::from_str(&content).unwrap()
}
```

### Error Design Guidelines

1. **Library code**: Define custom error types with `thiserror`
2. **Binary code**: Use `anyhow` for convenience
3. **Error messages**: lowercase, no punctuation ("failed to connect" not "Failed to connect.")
4. **Context**: Add context when propagating errors

```rust
// In libraries
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("connection failed")]
    Connection(#[source] sqlx::Error),
    
    #[error("query failed")]
    Query(#[source] sqlx::Error),
}

// In binaries
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let config = read_config()
        .context("failed to read configuration")?;
    Ok(())
}
```

## Testing

### Test Organization

```rust
// Unit tests in the same file
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_functionality() {
        // Test implementation
    }

    #[test]
    fn test_edge_cases() {
        // Test edge cases
    }

    #[test]
    #[should_panic(expected = "invalid input")]
    fn test_panic_conditions() {
        // Test panic scenarios
    }
}
```

### Integration Tests

Place integration tests in `tests/` directory:

```rust
// tests/integration_test.rs
use crate_name::public_api;

#[test]
fn test_end_to_end_workflow() {
    // Test public API as users would
}
```

### Documentation Tests

Include runnable examples in doc comments:

```rust
/// Parses a configuration from a string.
///
/// # Examples
///
/// ```
/// use mylib::parse_config;
///
/// let config = parse_config("port = 8080").unwrap();
/// assert_eq!(config.port, 8080);
/// ```
pub fn parse_config(input: &str) -> Result<Config, Error> {
    // Implementation
}
```

## Documentation

### Documentation Standards

Every public item must have documentation:

```rust
/// Manages database connections and queries.
///
/// This struct provides a connection pool and methods for
/// executing queries against the database.
///
/// # Examples
///
/// ```
/// use db::DatabaseManager;
///
/// let manager = DatabaseManager::new("postgres://...").await?;
/// let users = manager.get_users().await?;
/// ```
pub struct DatabaseManager {
    // ...
}

/// Connects to the database.
///
/// # Arguments
///
/// * `url` - Database connection URL
///
/// # Errors
///
/// Returns `DatabaseError::Connection` if the connection fails.
///
/// # Panics
///
/// Panics if called after `shutdown()`.
pub async fn connect(url: &str) -> Result<Self, DatabaseError> {
    // ...
}
```

### Documentation Sections

Use standard sections where applicable:

- `# Arguments` - Parameter descriptions
- `# Returns` - Return value description
- `# Errors` - Error conditions
- `# Panics` - Panic conditions
- `# Safety` - For unsafe functions
- `# Examples` - Usage examples

## Submitting Changes

### Before You Submit

1. **Run the full test suite**: `cargo test`
2. **Format your code**: `cargo fmt`
3. **Check for warnings**: `cargo clippy -- -D warnings`
4. **Update documentation**: `cargo doc --open`
5. **Add tests** for new functionality

### Pull Request Process

1. Create a feature branch from `main`
2. Make your changes following the guidelines above
3. Ensure all CI checks pass
4. Write a clear PR description explaining:
   - What changes you made
   - Why they were necessary
   - Any breaking changes
5. Request review from maintainers

### Commit Messages

Follow conventional commit format:

```
type(scope): brief description

Longer explanation if needed. Wrap at 72 characters.

Fixes #123
```

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`

### Using cargo xtask

This project uses `cargo xtask` for automation:

```bash
# Run all checks
cargo xtask check

# Update dependencies
cargo xtask update-deps

# Generate code
cargo xtask codegen
```

## Additional Resources

- [Blessed.rs](https://blessed.rs/crates)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [The Rust Programming Language Book](https://doc.rust-lang.org/book/)
- [Rust By Example](https://doc.rust-lang.org/rust-by-example/)
- [This Week in Rust](https://this-week-in-rust.org/)
- [Rust Design Patterns](https://rust-unofficial.github.io/patterns/)

## Questions?

If you have questions about contributing:

1. Check existing issues and discussions
2. Ask in the project's chat/forum
3. Open an issue with the question label

Thank you for contributing to AutoGPT.rs! Your efforts help make this project better for everyone.

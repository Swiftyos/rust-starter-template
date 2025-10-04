# Rust-Template

This is a basic template repo for rust projects

## Philosophy

This template aims to provide a pragmatic, maintainable, and scalable starting point for Rust projects. It encourages clear separation of concerns, automation of repetitive tasks, and a focus on developer experience. The goal is to help teams ship reliable software quickly, while keeping technical debt and complexity under control.

Key principles:
- **Automation first**: Use scripts and tools to automate builds, checks, and common workflows.
- **Clarity over cleverness**: Prefer readable, idiomatic Rust and simple project structure.
- **Incremental improvement**: Make it easy to refactor, test, and evolve the codebase.
- **Explicit dependencies**: Track and review dependencies to avoid bloat and supply chain risk.

## Best Practices

- **Use `xtask` for project automation**: Centralize custom scripts and workflows in the `xtask` crate.
- **Keep dependencies lean**: Regularly review and justify new dependencies. Use the `.dependency-baseline` file to track and enforce a dependency budget.
- **Document decisions**: Record architectural and dependency choices in the repo (see `CONTRIBUTING.md`).
- **Enforce formatting and linting**: Use `cargo fmt` and `cargo clippy` in pre-commit hooks.
- **Test thoroughly**: Use [nextest](https://nexte.st/) for fast, reliable test runs. Separate unit and integration tests.
- **Prefer small, focused PRs**: Make code reviews easier and reduce merge conflicts.

See [CONTRIBUTING.md](CONTRIBUTING.md) for more details and workflow guidelines.

### Dependency Budget

Every dependency increases maintenance and security risk. To keep things manageable, this template enforces a "dependency budget" —a maximum number of unique (non-dev) dependencies allowed in the workspace.

- The budget is set in `crates/xtask/src/cmds/core.rs` as `DEPENDENCY_BUDGET`.
- Typical values:
  - Small projects: 100–150
  - Medium projects: 200–300
  - Large monorepos: 300–400 (higher only with strong justification)
- Lower budgets encourage careful selection and regular pruning of dependencies.
- Adjust the budget as the project grows, but review increases critically.

**Best practices:**
- Justify and document every new dependency in PRs.
- Prefer the standard library and well-maintained crates.
- Regularly remove unused or obsolete dependencies.

A disciplined dependency budget keeps the project lightweight, secure, and easy to maintain.

## Setup

1. **Clone the repository:**
   ```bash
   git clone <repo-url>
   cd rust-template
   ```

2. **Install git hooks (recommended):**
   ```bash
   cargo x install-hooks
   ```

3. **Update the project name:**
   - Edit the `Cargo.toml` files and replace the package name with your project's name.

You're ready to start hacking!

## Cargo Aliases

The following cargo aliases are configured in `.cargo/config.toml`:

- `cargo x` - Run xtask commands
- `cargo xp` - Run xtask pre-commit checks
- `cargo t` - Run tests with nextest (default profile - unit tests only)
- `cargo ti` - Run integration tests with nextest
- `cargo a` - Run the main application binary

## Testing with Nextest

This project uses [nextest](https://nexte.st/) for running tests with different profiles configured in `.config/nextest.toml`:

### Test Profiles

- **default**: Runs only unit tests (lib and bin tests), excludes integration tests
  ```bash
  cargo t  # or cargo nextest run
  ```

- **vendor**: Runs only unit tests for vendor packages
  ```bash
  cargo nextest run --profile vendor
  ```
  Note: You'll need to configure the filter in `.config/nextest.toml` to specify vendor packages, e.g., `and (package(posthog) | package(openai))`

- **integration**: Runs only integration tests
  ```bash
  cargo ti  # or cargo nextest run --profile integration
  ```

### Limiting Tests to Specific Packages

To limit tests to vendor or non-vendor packages, modify the `default-filter` in the respective profile in `.config/nextest.toml`. Examples:

- To exclude vendor packages from default tests:
  ```toml
  default-filter = '(kind(lib) + kind(bin)) and not (package(posthog) | package(openai))'
  ```

- To run only vendor package tests:
  ```toml
  default-filter = '(kind(lib) + kind(bin)) and (package(posthog) | package(openai))'
  ```

### Watch Mode for Rapid TDD

For rapid test-driven development, use `cargo-watch` to automatically run tests when files change:

```bash
# Install cargo-watch if not already installed
cargo install cargo-watch

# Watch and run tests on file changes
cargo watch -x t  # Runs unit tests (using the 't' alias)
cargo watch -x ti  # Runs integration tests (using the 'ti' alias)

# Watch with custom commands
cargo watch -x "nextest run --profile vendor"  # Run vendor tests on change
cargo watch -x check -x t  # Check compilation then run tests

# Watch specific paths
cargo watch -w src -x t  # Only watch src directory

# Clear screen before each run for better readability
cargo watch -c -x t
``` 
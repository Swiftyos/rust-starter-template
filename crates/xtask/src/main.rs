//! # xtask
//!
//! This binary provides a set of developer automation tasks for the workspace, such as formatting,
//! linting, testing, building, cleaning, dependency auditing, and more. It is intended to be run
//! by developers to ensure code quality and consistency across the project.
//!
//! ## Usage
//!
//! Run with `cargo xtask <command>` or directly via `cargo run -p xtask -- <command>`.
//!
//! Each subcommand is documented below.

use crate::cmds::core::*;
use anyhow::Result;
use clap::{Parser, Subcommand};
use xshell::Shell;

mod cmds;

/// Command-line interface for the `xtask` binary.
///
/// This struct defines the available subcommands for developer automation tasks.
#[derive(Parser)]
#[command(name = "xtask")]
#[command(about = "Development task automation")]
struct Cli {
    /// The subcommand to execute.
    #[command(subcommand)]
    command: Commands,
}

/// Enumeration of all supported developer automation commands.
///
/// Each variant corresponds to a specific task that can be run in the workspace.
#[derive(Subcommand)]
enum Commands {
    /// Format all code in the workspace using `cargo fmt`.
    #[command(about = "Format all code in the workspace")]
    Fmt,

    /// Run Clippy linter on all workspace members.
    #[command(about = "Run clippy on all workspace members")]
    Lint,

    /// Run all tests in the workspace using `cargo test`.
    #[command(about = "Run all tests in the workspace")]
    Test,

    /// Check that code compiles without producing an executable.
    #[command(about = "Check that code compiles")]
    Check,

    /// Build all workspace members.
    ///
    /// # Arguments
    ///
    /// * `release` - If true, builds in release mode (`--release`).
    #[command(about = "Build all workspace members")]
    Build {
        /// Build in release mode (`--release`).
        #[arg(long)]
        release: bool,
    },

    /// Clean build artifacts using `cargo clean`.
    #[command(about = "Clean build artifacts")]
    Clean,

    /// Run all checks before committing (format, lint, test, etc.).
    #[command(about = "Run all checks before committing")]
    PreCommit,

    /// Count unique dependencies (excluding dev dependencies).
    ///
    /// # Arguments
    ///
    /// * `update` - If true, update the baseline to the current count.
    #[command(about = "Count unique dependencies (excluding dev dependencies)")]
    DepsBudget {
        /// Update the baseline to the current count.
        #[arg(long, help = "Update the baseline to the current count")]
        update: bool,
    },

    /// Audit dependencies for security vulnerabilities using `cargo audit`.
    #[command(about = "Audit dependencies for security vulnerabilities")]
    Audit,

    /// Update dependencies.
    ///
    /// # Arguments
    ///
    /// * `breaking` - If true, update all dependencies including incompatible versions.
    /// * `dry_run` - If true, run in dry-run mode to see what would be updated.
    #[command(about = "Update dependencies")]
    Update {
        /// Update all dependencies including incompatible versions.
        #[arg(long, help = "Update all dependencies including incompatible versions")]
        breaking: bool,
        /// Run in dry-run mode to see what would be updated.
        #[arg(long, help = "Run in dry-run mode to see what would be updated")]
        dry_run: bool,
    },

    /// Install git hooks for the project.
    #[command(about = "Install git hooks (e.g., pre-commit)")]
    InstallHooks,
}

/// Entry point for the `xtask` binary.
///
/// Parses command-line arguments and dispatches to the appropriate task handler.
/// Returns an error if any task fails.
///
/// # Errors
///
/// Returns an error if any of the invoked tasks fail.
fn main() -> Result<()> {
    let cli = Cli::parse();
    let sh = Shell::new()?;

    // Change to the workspace root directory before running any tasks.
    sh.change_dir(workspace_root());

    // Dispatch to the appropriate command handler.
    match cli.command {
        Commands::Fmt => format(&sh)?,
        Commands::Lint => lint(&sh)?,
        Commands::Test => test(&sh)?,
        Commands::Check => check(&sh)?,
        Commands::Build { release } => build(&sh, release)?,
        Commands::Clean => clean(&sh)?,
        Commands::PreCommit => pre_commit(&sh)?,
        Commands::DepsBudget { update } => deps_budget(&sh, update)?,
        Commands::Audit => audit(&sh)?,
        Commands::Update { breaking, dry_run } => update_deps(&sh, breaking, dry_run)?,
        Commands::InstallHooks => install_hooks(&sh)?,
    }

    Ok(())
}

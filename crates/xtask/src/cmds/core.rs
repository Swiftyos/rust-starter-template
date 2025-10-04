use anyhow::{Result, bail};
use std::fs;
use std::path::Path;
use xshell::{Shell, cmd};

/// Returns the root directory of the current Cargo workspace.
///
/// This function uses `cargo locate-project --workspace` to find the workspace's root `Cargo.toml`
/// and returns its parent directory as the workspace root.
///
/// # Returns
/// A `PathBuf` pointing to the workspace root directory.
pub fn workspace_root() -> std::path::PathBuf {
    let output = std::process::Command::new("cargo")
        .arg("locate-project")
        .arg("--workspace")
        .arg("--message-format=plain")
        .output()
        .unwrap()
        .stdout;
    let path = std::path::Path::new(std::str::from_utf8(&output).unwrap().trim());
    path.parent().unwrap().to_path_buf()
}

/// Formats all code in the workspace using `cargo fmt`.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
///
/// # Errors
/// Returns an error if formatting fails.
pub fn format(sh: &Shell) -> Result<()> {
    println!("🎨 Formatting code...");
    cmd!(sh, "cargo fmt --all").run()?;
    Ok(())
}

/// Runs Clippy linter on all targets and features in the workspace, denying warnings.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
///
/// # Errors
/// Returns an error if Clippy fails or finds warnings.
pub fn lint(sh: &Shell) -> Result<()> {
    println!("🔍 Running clippy...");
    cmd!(
        sh,
        "cargo clippy --all-targets --all-features -- -D warnings"
    )
    .run()?;
    Ok(())
}

/// Runs all tests in the workspace using `cargo nextest`.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
///
/// # Errors
/// Returns an error if any test fails.
pub fn test(sh: &Shell) -> Result<()> {
    println!("🧪 Running tests...");
    cmd!(sh, "cargo nextest run --all").run()?;
    Ok(())
}

/// Checks that all code in the workspace compiles using `cargo check`.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
///
/// # Errors
/// Returns an error if compilation fails.
pub fn check(sh: &Shell) -> Result<()> {
    println!("✓ Checking code...");
    cmd!(sh, "cargo check --all").run()?;
    Ok(())
}

/// Builds all workspace members, optionally in release mode.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
/// * `release` - If true, builds in release mode.
///
/// # Errors
/// Returns an error if the build fails.
pub fn build(sh: &Shell, release: bool) -> Result<()> {
    println!("🔨 Building project...");
    if release {
        cmd!(sh, "cargo build --all --release").run()?;
    } else {
        cmd!(sh, "cargo build --all").run()?;
    }
    Ok(())
}

/// Cleans build artifacts from the workspace using `cargo clean`.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
///
/// # Errors
/// Returns an error if cleaning fails.
pub fn clean(sh: &Shell) -> Result<()> {
    println!("🧹 Cleaning build artifacts...");
    cmd!(sh, "cargo clean").run()?;
    Ok(())
}

/// Runs all pre-commit checks: format, check, lint, test, and dependency budget.
///
/// # Arguments
/// * `sh` - The shell to run the commands in.
///
/// # Errors
/// Returns an error if any check fails.
pub fn pre_commit(sh: &Shell) -> Result<()> {
    println!("🚀 Running pre-commit checks...");
    format(sh)?;
    check(sh)?;
    lint(sh)?;
    test(sh)?;
    deps_budget(sh, true)?;
    println!("✅ All checks passed!");
    Ok(())
}

/// Counts unique (non-dev) dependencies in the workspace and checks against a budget.
/// Optionally updates the baseline count stored in `.dependency-baseline`.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
/// * `update` - If true, updates the baseline file with the current count.
///
/// # Errors
/// Returns an error if reading or writing the baseline file fails,
/// or if the dependency count exceeds the allowed budget.
pub fn deps_budget(sh: &Shell, update: bool) -> Result<()> {
    println!("📊 Counting unique dependencies...");

    let tree_output = cmd!(sh, "cargo tree -e no-dev --prefix none").read()?;

    let mut unique_deps = std::collections::HashSet::new();

    for line in tree_output.lines() {
        let cleaned = line.replace("(*)", "").trim().to_string();

        if !cleaned.is_empty() {
            unique_deps.insert(cleaned);
        }
    }

    let count = unique_deps.len();

    /// The maximum allowed number of unique (non-dev) dependencies in the workspace.
    ///
    /// This value should be set based on your project's size and your team's tolerance for dependency bloat.
    /// - For small projects, a budget of 100-150 is typical.
    /// - For medium projects, 200-300 is reasonable.
    /// - For large monorepos, 300-400 may be acceptable, but higher numbers should be justified.
    ///
    /// Lower budgets encourage careful dependency selection and regular pruning.
    /// Adjust this value as your project grows, but increases should be reviewed critically.
    const DEPENDENCY_BUDGET: usize = 150;
    const BASELINE_FILE: &str = ".dependency-baseline";

    let baseline = if Path::new(BASELINE_FILE).exists() {
        let content = fs::read_to_string(BASELINE_FILE)?;
        content.trim().parse::<usize>().unwrap_or(0)
    } else {
        0
    };

    println!("📦 Total unique dependencies (excluding dev): {count}");

    if baseline > 0 {
        println!("📈 Baseline: {baseline}");

        if count > baseline {
            println!(
                "⚠️  Warning: Dependency count increased from {baseline} to {count} (+{})",
                count - baseline
            );
        } else if count < baseline {
            println!(
                "✨ Great! Dependency count decreased from {baseline} to {count} (-{})",
                baseline - count
            );
        }
    } else {
        println!("⚠️  No baseline found. Run 'cargo xtask deps-budget --update' to create one.");
    }

    if count > DEPENDENCY_BUDGET {
        bail!("❌ Error: Dependency count ({count}) exceeds budget of {DEPENDENCY_BUDGET}!");
    }

    if update {
        fs::write(BASELINE_FILE, count.to_string())?;
        println!("✅ Baseline updated to {count} dependencies");
    }

    Ok(())
}

/// Audits dependencies for security vulnerabilities using `cargo audit`.
/// Installs `cargo-audit` if it is not already available.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
///
/// # Errors
/// Returns an error if installation or audit fails.
pub fn audit(sh: &Shell) -> Result<()> {
    println!("🔒 Auditing dependencies for security vulnerabilities...");

    let audit_installed = cmd!(sh, "cargo --list")
        .read()?
        .lines()
        .any(|line| line.trim().starts_with("audit"));

    if !audit_installed {
        println!("📦 Installing cargo-audit...");
        cmd!(sh, "cargo install cargo-audit").run()?;
    }

    cmd!(sh, "cargo audit").run()?;

    println!("✅ Security audit complete!");
    Ok(())
}

/// Updates dependencies in the workspace. Can perform a dry run, update only compatible dependencies,
/// or update all dependencies including breaking changes. Also runs tests and checks dependency budget after update.
///
/// # Arguments
/// * `sh` - The shell to run the command in.
/// * `breaking` - If true, updates all dependencies including breaking changes.
/// * `dry_run` - If true, only checks for updates without applying them.
///
/// # Errors
/// Returns an error if any command fails, or if tests fail after updating.
pub fn update_deps(sh: &Shell, breaking: bool, dry_run: bool) -> Result<()> {
    println!("🔄 Checking for dependency updates...");

    let outdated_installed = cmd!(sh, "cargo --list")
        .read()?
        .lines()
        .any(|line| line.trim().starts_with("outdated"));

    if !outdated_installed {
        println!("📦 Installing cargo-outdated...");
        cmd!(sh, "cargo install cargo-outdated").run()?;
    }

    println!("📊 Checking outdated dependencies...");
    cmd!(sh, "cargo outdated --root-deps-only").run()?;

    if dry_run {
        println!("\n🔍 Dry-run mode - no changes will be made");
        return Ok(());
    }

    if breaking {
        println!("\n⚠️  Updating all dependencies (including breaking changes)...");

        let upgrade_installed = cmd!(sh, "cargo --list")
            .read()?
            .lines()
            .any(|line| line.trim().starts_with("upgrade"));

        if !upgrade_installed {
            println!("📦 Installing cargo-edit...");
            cmd!(sh, "cargo install cargo-edit").run()?;
        }

        cmd!(sh, "cargo upgrade --incompatible").run()?;
        println!("✅ All dependencies updated!");
    } else {
        println!("\n📈 Updating compatible dependencies...");
        cmd!(sh, "cargo update").run()?;
        println!("✅ Compatible dependencies updated!");
    }

    println!("\n🧪 Running tests to verify updates...");
    test(sh)?;

    println!("\n📊 Checking dependency count after update...");
    deps_budget(sh, false)?;

    Ok(())
}

/// Installs git hooks for the project (e.g., pre-commit).
///
/// # Arguments
/// * `sh` - The shell to run the command in.
///
/// # Errors
/// Returns an error if installing hooks fails.
pub fn install_hooks(_sh: &Shell) -> Result<()> {
    println!("🪝 Installing git hooks...");

    let hooks_dir = workspace_root().join(".git").join("hooks");

    if !hooks_dir.exists() {
        bail!("❌ .git/hooks directory not found. Are you in a git repository?");
    }

    let pre_commit_hook = hooks_dir.join("pre-commit");

    let hook_content = r#"#!/bin/sh
# Pre-commit hook that runs cargo xtask pre-commit

echo "Running pre-commit checks..."

# Ensure we're in the repository root
cd "$(git rev-parse --show-toplevel)" || exit 1

# Find cargo in common locations if not in PATH
if ! command -v cargo >/dev/null 2>&1; then
    # Try common Rust installation paths
    if [ -f "$HOME/.cargo/bin/cargo" ]; then
        export PATH="$HOME/.cargo/bin:$PATH"
    elif [ -f "/usr/local/cargo/bin/cargo" ]; then
        export PATH="/usr/local/cargo/bin:$PATH"
    else
        echo "❌ Error: cargo not found in PATH"
        echo "   Please ensure Rust is installed and cargo is in your PATH"
        exit 1
    fi
fi

# Run cargo xtask pre-commit using cargo run to ensure it works
cargo run -p xtask -- pre-commit

# Capture the exit code
RESULT=$?

if [ $RESULT -ne 0 ]; then
    echo ""
    echo "❌ Pre-commit checks failed. Please fix the issues above and try again."
    echo "   To bypass this hook (not recommended), use: git commit --no-verify"
    exit 1
fi

echo "✅ Pre-commit checks passed!"
exit 0"#;

    fs::write(&pre_commit_hook, hook_content)?;

    // Make the hook executable on Unix systems
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&pre_commit_hook)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&pre_commit_hook, perms)?;
    }

    println!("✅ Git hooks installed successfully!");
    println!("   Pre-commit hook will run 'cargo xtask pre-commit' before each commit.");
    println!("   To bypass (not recommended): git commit --no-verify");

    Ok(())
}

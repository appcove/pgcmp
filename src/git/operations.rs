use git2::Repository;
use std::path::Path;

pub fn is_git_repo(path: &Path) -> bool {
    Repository::discover(path).is_ok()
}

pub fn init_repo(path: &Path) -> anyhow::Result<Repository> {
    let repo = Repository::init(path)?;
    Ok(repo)
}

/// Run `git` in the project directory, returning its trimmed stdout.
/// A non-zero exit is an error carrying git's stderr.
pub fn run_git(path: &Path, args: &[&str]) -> Result<String, String> {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(path)
        .output()
        .map_err(|e| format!("could not run git: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        // git reports some failures (e.g. a rejected commit) on stdout
        let detail = if stderr.trim().is_empty() {
            stdout.trim()
        } else {
            stderr.trim()
        };
        Err(format!("git {} failed: {}", args.join(" "), detail))
    }
}

/// Stage and commit everything in the project directory.
/// Returns `false` when there was nothing to commit.
pub fn commit_all(path: &Path, message: &str) -> Result<bool, String> {
    run_git(path, &["add", "-A"])?;
    if run_git(path, &["status", "--porcelain"])?.is_empty() {
        return Ok(false);
    }
    run_git(path, &["commit", "-m", message])?;
    Ok(true)
}

/// Whether CONFIG.toml exists but is not git-ignored, so committing everything
/// would commit its passwords.
pub fn config_exposed(path: &Path) -> bool {
    path.join("CONFIG.toml").exists()
        && run_git(path, &["check-ignore", "-q", "CONFIG.toml"]).is_err()
}

/// Commit changes already in the working tree, before pgcmp writes anything.
/// Returns `false` when there was nothing to commit.
///
/// Skipped while CONFIG.toml is exposed (a project whose .gitignore has not
/// been written yet), so its passwords are never committed.
pub fn commit_existing_changes(path: &Path, message: &str) -> Result<bool, String> {
    if config_exposed(path) {
        return Ok(false);
    }
    commit_all(path, message)
}

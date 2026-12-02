use crate::App;
use crate::cli::ResetArgs;
use crate::commands::pull::pull_databases;
use crate::config::Config;
use crate::db::postgres::MIGRATION_TEMPLATE;
use crate::git;
use anyhow::{Context, bail};
use std::fs;

/// Start a fresh migration: pull both schemas, empty MIGRATION.sql, and commit.
/// Stops at the first failure.
///
/// Uncommitted changes are committed before anything is touched, so the
/// migration being cleared stays in git history.
pub async fn run_reset(app: &'static App, _args: ResetArgs) -> anyhow::Result<()> {
    let config = Config::load(&app.path).context("Failed to load CONFIG.toml")?;

    if !app.path.join(".git").is_dir() {
        bail!(
            "{} is not a git repository; run `pgcmp init` first",
            app.path.display()
        );
    }
    if git::config_exposed(&app.path) {
        bail!(
            "CONFIG.toml is not git-ignored; add it to .gitignore so its passwords are not committed"
        );
    }

    if git::commit_all(&app.path, "pgcmp: auto-commit changes before reset")
        .map_err(anyhow::Error::msg)?
    {
        println!("Committed existing changes");
    }

    pull_databases(app, &config, true, true).await?;

    let migration_path = app.path.join("MIGRATION.sql");
    fs::write(&migration_path, MIGRATION_TEMPLATE)
        .with_context(|| format!("Failed to write {}", migration_path.display()))?;
    println!("Cleared MIGRATION.sql");

    if git::commit_all(&app.path, "pgcmp: reset migration and pull schemas")
        .map_err(anyhow::Error::msg)?
    {
        println!("Committed reset");
    } else {
        println!("Nothing changed; nothing to commit");
    }

    println!("Ready to go!");
    Ok(())
}

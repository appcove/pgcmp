use crate::App;
use crate::cli::PullArgs;
use crate::config::{Config, DbConfig};
use crate::db::postgres::{DbPool, SchemaExtractor};
use crate::schema::{SchemaObject, write_objects_by_schema};
use anyhow::Context;
use std::fs;
use std::path::Path;

pub async fn run_pull(app: &'static App, args: PullArgs) -> anyhow::Result<()> {
    let config = Config::load(&app.path).context("Failed to load CONFIG.toml")?;
    pull_databases(app, &config, !args.old_only, !args.new_only).await?;
    println!("Pull complete!");
    Ok(())
}

/// Pull the selected databases into `new.database/` and `old.database/`.
/// Both are extracted concurrently and nothing is written unless every
/// extraction succeeds, so a failure leaves both directories as they were.
pub(crate) async fn pull_databases(
    app: &App,
    config: &Config,
    new: bool,
    old: bool,
) -> anyhow::Result<()> {
    let (new_objects, old_objects) = tokio::try_join!(
        async {
            if !new {
                return Ok(None);
            }
            extract_database("new", config.new.as_ref()).await.map(Some)
        },
        async {
            if !old {
                return Ok(None);
            }
            extract_database("old", config.old.as_ref()).await.map(Some)
        },
    )?;

    if let Some(objects) = new_objects {
        write_database(&app.path.join("new.database"), &objects)?;
    }
    if let Some(objects) = old_objects {
        write_database(&app.path.join("old.database"), &objects)?;
    }
    Ok(())
}

/// Extract one database's schema. `label` is "new" or "old".
async fn extract_database(
    label: &str,
    config: Option<&DbConfig>,
) -> anyhow::Result<Vec<SchemaObject>> {
    let config =
        config.with_context(|| format!("No '{label}' database configured in CONFIG.toml"))?;

    println!("Connecting to {label} database...");
    let pool = DbPool::connect(&config.connection_string())
        .await
        .with_context(|| format!("Failed to connect to {label} database"))?;

    println!("Extracting schema from {label} database...");
    SchemaExtractor::new(&pool)
        .extract_all()
        .await
        .with_context(|| format!("Failed to extract schema from {label} database"))
}

/// Write extracted objects to `dir`, replacing its contents.
fn write_database(dir: &Path, objects: &[SchemaObject]) -> anyhow::Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir)?;

    write_objects_by_schema(dir, objects)?;
    println!("Wrote {} objects to {}", objects.len(), dir.display());
    Ok(())
}

//! The `erag:update-manifest` command.

use laravel::console::{Console, command};

use crate::config::Config;

/// Write the configured manifest to public/manifest.json.
#[command("erag:update-manifest")]
pub async fn update_manifest(console: &mut Console) -> laravel::Result<()> {
    Config::current().manifest().save().await?;
    console.success("The manifest was written to public/manifest.json.");

    Ok(())
}

pub mod apply;
pub mod check;
pub mod provider;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Args;

use crate::config;

#[derive(Args)]
pub struct ConfigArg {
    /// Path to the config file.
    /// Default: %APPDATA%\windowsill\windowsill.toml.
    #[arg(long, env = "SILL_CONFIG")]
    config: Option<PathBuf>,
}

impl ConfigArg {
    /// The config file to use: `--config`, then `SILL_CONFIG` (clap reads both),
    /// then `%APPDATA%\windowsill\windowsill.toml`.
    pub fn path(self) -> Result<PathBuf> {
        if let Some(path) = self.config {
            return Ok(path);
        }
        let appdata = dirs::config_dir().context("cannot find the %APPDATA% folder")?;
        let path = appdata.join("windowsill").join("windowsill.toml");
        if config::create_if_missing(&path)? {
            eprintln!("Created a new config file: {}", path.display());
        }
        Ok(path)
    }
}

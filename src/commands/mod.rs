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
    /// Default: %LOCALAPPDATA%\windowsill\windowsill.toml.
    #[arg(long, env = "SILL_CONFIG")]
    config: Option<PathBuf>,
}

impl ConfigArg {
    /// The config file to use: `--config`, then `SILL_CONFIG` (clap reads both),
    /// then `%LOCALAPPDATA%\windowsill\windowsill.toml`.
    pub fn path(self) -> Result<PathBuf> {
        if let Some(path) = self.config {
            return Ok(path);
        }
        let dir = dirs::data_local_dir().context("cannot find the %LOCALAPPDATA% folder")?;
        let path = dir.join("windowsill").join("windowsill.toml");
        if config::create_if_missing(&path)? {
            eprintln!("Created a new config file: {}", path.display());
        }
        Ok(path)
    }
}

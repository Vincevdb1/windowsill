pub mod apply;
pub mod check;
pub mod import;
pub mod provider;
pub mod update;

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Args;

use crate::config;
use crate::providers::Provider;
use crate::state::State;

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

pub fn save_state(path: &Path, managed: &BTreeSet<String>, provider: &dyn Provider) -> Result<()> {
    let installed = provider.installed()?;
    let winget = managed
        .iter()
        .map(|id| (id.clone(), installed.get(id).cloned().unwrap_or_default()))
        .collect();
    State::new(winget).save(path)
}

pub fn confirm(question: &str) -> Result<bool> {
    print!("{question} [y/N] ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

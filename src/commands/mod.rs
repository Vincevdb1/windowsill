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
use owo_colors::OwoColorize;

use crate::state::State;
use crate::{config, ui};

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
            ui::info(format!(
                "Created a new config file: {}",
                path.display().underline()
            ));
        }
        Ok(path)
    }
}

pub fn save_state(path: &Path, managed: BTreeSet<String>) -> Result<()> {
    State::new(managed).save(path)
}

pub fn confirm(question: &str) -> Result<bool> {
    anstream::print!(
        "\n{} {} {} ",
        "?".cyan().bold(),
        question.bold(),
        "[y/N]".dimmed()
    );
    anstream::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

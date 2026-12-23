use anstream::println;
use anyhow::{Result, bail};
use clap::{Subcommand, ValueEnum};
use owo_colors::OwoColorize;

use super::confirm;
use crate::providers::{Provider, ProviderName, refresh_env};
use crate::ui;

#[derive(Subcommand)]
pub enum ProviderCommand {
    /// Show the package tools that sill supports, and which are installed.
    List,
    /// Install a package tool, such as winget.
    Install { provider: ProviderName },
}

pub fn run(command: ProviderCommand) -> Result<()> {
    match command {
        ProviderCommand::List => {
            list();
            Ok(())
        }
        ProviderCommand::Install { provider } => install(provider),
    }
}

/// Get a provider, and offer to install its tool when it is missing.
pub fn ensure(provider: ProviderName, yes: bool) -> Result<Box<dyn Provider>> {
    if !provider.is_available() {
        refresh_env()?;
    }
    if !provider.is_available() {
        let name = provider.name();
        if !yes && !confirm(&format!("{name} is not installed. Install it now?"))? {
            bail!("{name} is not installed");
        }
        install(provider)?;
    }
    provider.create()
}

fn list() {
    for provider in ProviderName::value_variants() {
        if provider.is_available() {
            println!(
                "  {} {:<10} {}",
                "✓".green().bold(),
                provider.name().bold(),
                "available".green()
            );
        } else {
            println!(
                "  {} {:<10} {}",
                "✗".red().bold(),
                provider.name().bold(),
                "not installed".dimmed()
            );
        }
    }
}

fn install(provider: ProviderName) -> Result<()> {
    let name = provider.name();
    if provider.is_available() {
        ui::success(format!("{} is already available.", name.bold()));
        return Ok(());
    }
    provider.install_tool()?;
    ui::success(format!("{} is installed.", name.bold()));
    Ok(())
}

use anstream::println;
use anyhow::Result;
use clap::{Subcommand, ValueEnum};
use owo_colors::OwoColorize;

use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::ui;

#[derive(Subcommand)]
pub enum ProviderCommand {
    /// Show the package tools that sill supports, and which are installed.
    List,
    /// Install a package tool, such as winget.
    Install { provider: ProviderName },
}

#[derive(Clone, Copy, ValueEnum)]
pub enum ProviderName {
    Winget,
}

impl ProviderName {
    pub fn name(self) -> &'static str {
        match self {
            Self::Winget => "winget",
        }
    }

    fn is_available(self) -> bool {
        match self {
            Self::Winget => Winget::is_available(),
        }
    }

    fn install_tool(self) -> Result<()> {
        match self {
            Self::Winget => Winget::install_tool(),
        }
    }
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

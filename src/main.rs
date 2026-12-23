#[cfg(not(windows))]
compile_error!(
    "sill is a Windows program. Build it for a Windows target, such as x86_64-pc-windows-gnu."
);

mod check;
mod commands;
mod config;
mod providers;
mod state;
mod ui;

use anyhow::Result;
use clap::{Parser, Subcommand};

use commands::ConfigArg;
use commands::apply::ApplyArgs;
use commands::import::ImportArgs;
use commands::provider::ProviderCommand;
use commands::update::UpdateArgs;

#[derive(Parser)]
#[command(name = "sill", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show what `apply` would do. Changes nothing.
    Check(ConfigArg),
    /// Install, change, and remove packages so this machine matches the config.
    Apply(ApplyArgs),
    /// Update the packages in the config that have no pinned version.
    Update(UpdateArgs),
    /// Pick installed packages and add them to the config.
    Import(ImportArgs),
    /// Manage the package tools that sill uses.
    Provider {
        #[command(subcommand)]
        command: ProviderCommand,
    },
}

fn main() {
    if let Err(error) = run(Cli::parse().command) {
        ui::error(&error);
        std::process::exit(1);
    }
}

fn run(command: Command) -> Result<()> {
    match command {
        Command::Check(config) => commands::check::run(config),
        Command::Apply(args) => commands::apply::run(args),
        Command::Update(args) => commands::update::run(args),
        Command::Import(args) => commands::import::run(args),
        Command::Provider { command } => commands::provider::run(command),
    }
}

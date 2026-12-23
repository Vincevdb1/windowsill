#[cfg(not(windows))]
compile_error!(
    "sill is a Windows program. Build it for a Windows target, such as x86_64-pc-windows-gnu."
);

mod check;
mod commands;
mod config;
mod providers;
mod state;

use anyhow::Result;
use clap::{Parser, Subcommand};

use commands::ConfigArg;
use commands::apply::ApplyArgs;
use commands::provider::ProviderCommand;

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
    /// Install the missing packages, and remove the managed packages that left the config.
    Apply(ApplyArgs),
    /// Manage the package tools that sill uses.
    Provider {
        #[command(subcommand)]
        command: ProviderCommand,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Check(config) => commands::check::run(config),
        Command::Apply(args) => commands::apply::run(args),
        Command::Provider { command } => commands::provider::run(command),
    }
}

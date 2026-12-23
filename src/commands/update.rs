use anstream::println;
use anyhow::{Result, bail};
use clap::Args;
use owo_colors::{AnsiColors, OwoColorize};

use super::{ConfigArg, confirm};
use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::{config, state, ui};

#[derive(Args)]
pub struct UpdateArgs {
    #[command(flatten)]
    config: ConfigArg,
    /// Do not ask for confirmation.
    #[arg(long)]
    yes: bool,
}

pub fn run(args: UpdateArgs) -> Result<()> {
    let provider = Winget::new()?;
    let config = config::load(&args.config.path()?)?;
    let state_path = state::path()?;
    let state = state::load(&state_path)?;
    let installed = provider.installed()?;

    let width = config
        .winget
        .iter()
        .map(|package| package.id.len())
        .max()
        .unwrap_or(0);
    let mut failed: Vec<&str> = Vec::new();
    let mut to_update: Vec<&str> = Vec::new();
    for package in &config.winget {
        let id = package.id.as_str();
        let Some(now) = installed.get(id) else {
            continue;
        };
        if package.version.is_some() || !state.winget.contains(id) {
            continue;
        }
        match provider.latest(id) {
            Ok(latest) if latest != *now => {
                println!(
                    "  {} {id:<width$}  {} → {}",
                    "↑".cyan().bold(),
                    now.dimmed(),
                    latest.green()
                );
                to_update.push(id);
            }
            Ok(_) => {}
            Err(error) => {
                ui::error(&error);
                failed.push(id);
            }
        }
    }

    if !to_update.is_empty() {
        let question = format!(
            "Update {} package{}?",
            to_update.len(),
            if to_update.len() == 1 { "" } else { "s" }
        );
        if !args.yes && !confirm(&question)? {
            ui::warn("Stopped. Nothing changed.");
            return Ok(());
        }
        for id in &to_update {
            ui::step("Updating", id);
            match provider.update(id) {
                Ok(_) => ui::success("Done."),
                Err(error) => {
                    ui::error(&error);
                    failed.push(id);
                }
            }
        }
    }

    let updated = to_update.iter().filter(|id| !failed.contains(id)).count();
    if to_update.is_empty() && failed.is_empty() {
        ui::success("Everything is up to date.");
        return Ok(());
    }
    ui::summary(&[
        (updated, "updated", AnsiColors::Green),
        (failed.len(), "failed", AnsiColors::Red),
    ]);
    if !failed.is_empty() {
        bail!("cannot update: {}", failed.join(", "));
    }
    Ok(())
}

use anstream::println;
use anyhow::{Result, bail};
use clap::Args;
use owo_colors::{AnsiColors, OwoColorize};

use super::provider::ensure;
use super::{ConfigArg, confirm};
use crate::providers::Provider;
use crate::{check, config, state, ui};

#[derive(Args)]
pub struct UpdateArgs {
    #[command(flatten)]
    config: ConfigArg,
    /// Do not ask for confirmation.
    #[arg(long)]
    yes: bool,
}

pub fn run(args: UpdateArgs) -> Result<()> {
    let config = config::load(&args.config.path()?)?;
    let state = state::load(&state::path()?)?;

    let width = config
        .packages
        .values()
        .flatten()
        .map(|package| package.id.len())
        .max()
        .unwrap_or(0);
    let mut failed: Vec<&str> = Vec::new();
    let mut to_update: Vec<(&dyn Provider, &str)> = Vec::new();
    let mut providers = Vec::new();
    for (name, packages) in &config.packages {
        let Some(managed) = state.managed.get(name) else {
            continue;
        };
        let packages: Vec<&str> = packages
            .iter()
            .filter(|package| package.version.is_none() && managed.contains(&package.id))
            .map(|package| package.id.as_str())
            .collect();
        if !packages.is_empty() {
            providers.push((*name, ensure(*name, args.yes)?, packages));
        }
    }
    for (name, provider, packages) in &providers {
        let mut note = Some(provider.refresh()?.unwrap_or_default());
        let installed = provider.installed()?;
        for &id in packages {
            let Some(now) = installed.get(id) else {
                continue;
            };
            match provider.latest(id) {
                Ok(latest) if check::is_newer(&latest, now) => {
                    if let Some(note) = note.take() {
                        println!("{}  {}", name.name().bold(), note.green());
                    }
                    println!(
                        "  {} {id:<width$}  {} → {}",
                        "↑".cyan().bold(),
                        now.dimmed(),
                        latest.green()
                    );
                    to_update.push((provider.as_ref(), id));
                }
                Ok(_) => {}
                Err(error) => {
                    ui::error(&error);
                    failed.push(id);
                }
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
        for &(provider, id) in &to_update {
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

    let updated = to_update
        .iter()
        .filter(|(_, id)| !failed.contains(id))
        .count();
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

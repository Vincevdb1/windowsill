use std::collections::BTreeSet;

use anyhow::{Result, bail};
use clap::Args;

use super::{ConfigArg, confirm, save_state};
use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::{config, state};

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

    let mut failed: Vec<&str> = Vec::new();
    let mut to_update: Vec<&str> = Vec::new();
    for package in &config.winget {
        let id = package.id.as_str();
        let Some(now) = installed.get(id) else {
            continue;
        };
        if package.version.is_some() || !state.winget.contains_key(id) {
            continue;
        }
        match provider.latest(id) {
            Ok(latest) if latest != *now => {
                println!("↑ {id} {now} → {latest}");
                to_update.push(id);
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("Failed: {error:#}");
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
            println!("Stopped. Nothing changed.");
            return Ok(());
        }
        for id in &to_update {
            println!("\nUpdating {id}...");
            if let Err(error) = provider.update(id) {
                eprintln!("Failed: {error:#}");
                failed.push(id);
            }
        }
        let managed: BTreeSet<String> = state.winget.into_keys().collect();
        save_state(&state_path, &managed, &provider)?;
    }

    let updated = to_update.iter().filter(|id| !failed.contains(id)).count();
    println!("\n{updated} updated, {} failed.", failed.len());
    if !failed.is_empty() {
        bail!("cannot update: {}", failed.join(", "));
    }
    Ok(())
}

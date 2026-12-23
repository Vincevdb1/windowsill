use std::collections::HashSet;

use anyhow::{Result, bail};
use clap::Args;

use super::check::{make_plan, print_plan};
use super::{ConfigArg, confirm, save_state};
use crate::check::{self, Action};
use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::state;

#[derive(Args)]
pub struct ApplyArgs {
    #[command(flatten)]
    config: ConfigArg,
    /// Do not ask for confirmation.
    #[arg(long)]
    yes: bool,
}

pub fn run(args: ApplyArgs) -> Result<()> {
    let provider = Winget::new()?;
    let state_path = state::path()?;
    let actions = make_plan(&args.config.path()?, &state_path, &provider)?;
    print_plan(&actions);
    let work: Vec<&Action> = actions
        .iter()
        .filter(|action| !matches!(action, Action::Unchanged(_)))
        .collect();
    if work.is_empty() {
        save_state(
            &state_path,
            &check::managed_after(&actions, &HashSet::new()),
            &provider,
        )?;
        println!("Nothing to do.");
        return Ok(());
    }
    if !args.yes && !confirm(&format!("Change {} packages?", work.len()))? {
        println!("Stopped. Nothing changed.");
        return Ok(());
    }

    let mut failed = HashSet::new();
    for action in &work {
        let result = match action {
            Action::Install { id, version } => {
                println!("\nInstalling {id}...");
                provider.install(id, version.as_deref())
            }
            Action::Change { id, to, .. } => {
                println!("\nChanging {id} to {to}...");
                provider.install(id, Some(to))
            }
            Action::Remove(id) => {
                println!("\nRemoving {id}...");
                provider.remove(id)
            }
            Action::Unchanged(_) => Ok(()),
        };
        if let Err(error) = result {
            eprintln!("Failed: {error:#}");
            failed.insert(action.id());
        }
    }
    save_state(
        &state_path,
        &check::managed_after(&actions, &failed),
        &provider,
    )?;

    println!(
        "\n{} done, {} failed.",
        work.len() - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        let mut failed: Vec<&str> = failed.into_iter().collect();
        failed.sort_unstable();
        bail!("failed: {}", failed.join(", "));
    }
    Ok(())
}

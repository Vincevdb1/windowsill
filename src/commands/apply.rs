use std::collections::HashSet;

use anyhow::{Result, bail};
use clap::Args;
use owo_colors::AnsiColors;

use super::check::{make_plan, print_plan};
use super::{ConfigArg, confirm, save_state};
use crate::check::{self, Action};
use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::{state, ui};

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
        save_state(&state_path, check::managed_after(&actions, &HashSet::new()))?;
        ui::success("Nothing to do.");
        return Ok(());
    }
    if !args.yes && !confirm(&format!("Change {} packages?", work.len()))? {
        ui::warn("Stopped. Nothing changed.");
        return Ok(());
    }

    let mut failed = HashSet::new();
    for action in &work {
        let result = match action {
            Action::Install { id, version } => {
                ui::step("Installing", id);
                provider.install(id, version.as_deref())
            }
            Action::Change { id, to, .. } => {
                ui::step("Changing", &format!("{id} → {to}"));
                provider.install(id, Some(to))
            }
            Action::Remove(id) => {
                ui::step("Removing", id);
                provider.remove(id)
            }
            Action::Unchanged(_) => Ok(()),
        };
        match result {
            Ok(()) => ui::success("Done."),
            Err(error) => {
                ui::error(&error);
                failed.insert(action.id());
            }
        }
    }
    save_state(&state_path, check::managed_after(&actions, &failed))?;

    ui::summary(&[
        (work.len() - failed.len(), "done", AnsiColors::Green),
        (failed.len(), "failed", AnsiColors::Red),
    ]);
    if !failed.is_empty() {
        let mut failed: Vec<&str> = failed.into_iter().collect();
        failed.sort_unstable();
        bail!("failed: {}", failed.join(", "));
    }
    Ok(())
}

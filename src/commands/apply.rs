use std::collections::{BTreeMap, HashSet};

use anyhow::{Result, bail};
use clap::Args;
use owo_colors::AnsiColors;

use super::check::{make_plan, print_plan};
use super::provider::ensure;
use super::{ConfigArg, confirm, save_state};
use crate::check::{self, Action};
use crate::providers::Provider;
use crate::{config, state, ui};

#[derive(Args)]
pub struct ApplyArgs {
    #[command(flatten)]
    config: ConfigArg,
    /// Do not ask for confirmation.
    #[arg(long)]
    yes: bool,
}

pub fn run(args: ApplyArgs) -> Result<()> {
    let config = config::load(&args.config.path()?)?;
    let state_path = state::path()?;
    let plans = make_plan(&config, &state::load(&state_path)?)?;
    print_plan(&plans);
    let work = plans
        .iter()
        .flat_map(|plan| &plan.actions)
        .filter(|action| !matches!(action, Action::Unchanged(_)))
        .count();
    if work > 0 && !args.yes && !confirm(&format!("Change {work} packages?"))? {
        ui::warn("Stopped. Nothing changed.");
        return Ok(());
    }

    let mut managed = BTreeMap::new();
    let mut all_failed = Vec::new();
    for plan in &plans {
        let mut failed = HashSet::new();
        let work: Vec<&Action> = plan
            .actions
            .iter()
            .filter(|action| !matches!(action, Action::Unchanged(_)))
            .collect();
        if !work.is_empty() {
            match ensure(plan.name, args.yes) {
                Ok(provider) => {
                    for action in work {
                        if let Err(error) = run_action(provider.as_ref(), action) {
                            ui::error(&error);
                            failed.insert(action.id());
                        }
                    }
                }
                Err(error) => {
                    ui::error(&error);
                    failed.extend(work.iter().map(|action| action.id()));
                }
            }
        }
        managed.insert(plan.name, check::managed_after(&plan.actions, &failed));
        all_failed.extend(failed);
    }
    save_state(&state_path, managed)?;

    if work == 0 {
        ui::success("Nothing to do.");
        return Ok(());
    }
    ui::summary(&[
        (work - all_failed.len(), "done", AnsiColors::Green),
        (all_failed.len(), "failed", AnsiColors::Red),
    ]);
    if !all_failed.is_empty() {
        all_failed.sort_unstable();
        bail!("failed: {}", all_failed.join(", "));
    }
    Ok(())
}

fn run_action(provider: &dyn Provider, action: &Action) -> Result<()> {
    match action {
        Action::Install { id, version } => {
            ui::step("Installing", id);
            provider.install(id, version.as_deref())?;
        }
        Action::Change { id, to, .. } => {
            ui::step("Changing", &format!("{id} → {to}"));
            provider.install(id, Some(to))?;
        }
        Action::Remove(id) => {
            ui::step("Removing", id);
            provider.remove(id)?;
        }
        Action::Unchanged(_) => return Ok(()),
    }
    ui::success("Done.");
    Ok(())
}

use anstream::println;
use anyhow::Result;
use owo_colors::{AnsiColors, OwoColorize};

use super::{ConfigArg, providers};
use crate::check::{self, Action};
use crate::config::Config;
use crate::providers::{Installed, ProviderName};
use crate::state::State;
use crate::{config, state, ui};

pub struct Plan {
    pub name: ProviderName,
    pub available: bool,
    pub actions: Vec<Action>,
}

pub fn run(config: ConfigArg) -> Result<()> {
    let config = config::load(&config.path()?)?;
    let state = state::load(&state::path()?)?;
    print_plan(&make_plan(&config, &state)?);
    Ok(())
}

pub fn make_plan(config: &Config, state: &State) -> Result<Vec<Plan>> {
    providers(config, state)
        .into_iter()
        .map(|name| {
            let desired = config.packages.get(&name).map_or(&[][..], Vec::as_slice);
            let managed = state.managed.get(&name).cloned().unwrap_or_default();
            let available = name.is_available();
            // With managed packages, a missing tool is an error: an empty list would forget them.
            let installed = if available || !managed.is_empty() {
                name.create()?.installed()?
            } else {
                Installed::new([])
            };
            Ok(Plan {
                name,
                actions: check::compute(desired, &installed, &managed),
                available,
            })
        })
        .collect()
}

pub fn print_plan(plans: &[Plan]) {
    let width = plans
        .iter()
        .flat_map(|plan| &plan.actions)
        .map(|action| action.id().len())
        .max()
        .unwrap_or(0);
    let (mut install, mut change, mut remove, mut unchanged) = (0, 0, 0, 0);
    for plan in plans {
        let note = if plan.available {
            ""
        } else {
            " (not installed)"
        };
        println!("{}{}", plan.name.name().bold(), note.yellow());
        for action in &plan.actions {
            match action {
                Action::Install { id, version } => {
                    install += 1;
                    let version = version.as_deref().unwrap_or_default();
                    println!(
                        "  {} {id:<width$}  {}",
                        "+".green().bold(),
                        version.dimmed()
                    );
                }
                Action::Change { id, from, to } => {
                    change += 1;
                    println!(
                        "  {} {id:<width$}  {} → {}",
                        "~".yellow().bold(),
                        from.dimmed(),
                        to.yellow()
                    );
                }
                Action::Remove(id) => {
                    remove += 1;
                    println!("  {} {}", "-".red().bold(), id.red());
                }
                Action::Unchanged(id) => {
                    unchanged += 1;
                    println!("  {}", format!("= {id}").dimmed());
                }
            }
        }
    }
    ui::summary(&[
        (install, "to install", AnsiColors::Green),
        (change, "to change", AnsiColors::Yellow),
        (remove, "to remove", AnsiColors::Red),
        (unchanged, "unchanged", AnsiColors::Default),
    ]);
}

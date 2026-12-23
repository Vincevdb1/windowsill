use std::path::Path;

use anstream::println;
use anyhow::Result;
use owo_colors::{AnsiColors, OwoColorize};

use super::ConfigArg;
use crate::check::{self, Action};
use crate::providers::{Provider, ProviderName};
use crate::{config, state, ui};

pub fn run(config: ConfigArg) -> Result<()> {
    let actions = make_plan(
        &config.path()?,
        &state::path()?,
        &*ProviderName::Winget.create()?,
    )?;
    print_plan(&actions);
    Ok(())
}

pub fn make_plan(config: &Path, state: &Path, provider: &dyn Provider) -> Result<Vec<Action>> {
    let config = config::load(config)?;
    let managed = state::load(state)?.winget;
    let installed = provider.installed()?;
    Ok(check::compute(&config.winget, &installed, &managed))
}

pub fn print_plan(actions: &[Action]) {
    let width = actions
        .iter()
        .map(|action| action.id().len())
        .max()
        .unwrap_or(0);
    let (mut install, mut change, mut remove) = (0, 0, 0);
    for action in actions {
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
            Action::Unchanged(id) => println!("  {}", format!("= {id}").dimmed()),
        }
    }
    let unchanged = actions.len() - install - change - remove;
    ui::summary(&[
        (install, "to install", AnsiColors::Green),
        (change, "to change", AnsiColors::Yellow),
        (remove, "to remove", AnsiColors::Red),
        (unchanged, "unchanged", AnsiColors::Default),
    ]);
}

use std::path::Path;

use anyhow::Result;

use super::ConfigArg;
use crate::check::{self, Action};
use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::{config, state};

pub fn run(config: ConfigArg) -> Result<()> {
    let actions = make_plan(&config.path()?, &state::path()?, &Winget::new()?)?;
    print_plan(&actions);
    Ok(())
}

pub fn make_plan(config: &Path, state: &Path, provider: &dyn Provider) -> Result<Vec<Action>> {
    let config = config::load(config)?;
    let managed = state::load(state)?.winget.into_keys().collect();
    let installed = provider.installed()?;
    Ok(check::compute(&config.winget, &installed, &managed))
}

pub fn print_plan(actions: &[Action]) {
    let (mut install, mut change, mut remove) = (0, 0, 0);
    for action in actions {
        match action {
            Action::Install { id, version } => {
                install += 1;
                match version {
                    Some(version) => println!("+ {id}@{version}"),
                    None => println!("+ {id}"),
                }
            }
            Action::Change { id, from, to } => {
                change += 1;
                println!("~ {id} {from} → {to}");
            }
            Action::Remove(id) => {
                remove += 1;
                println!("- {id}");
            }
            Action::Unchanged(id) => println!("= {id}"),
        }
    }
    let unchanged = actions.len() - install - change - remove;
    println!(
        "\n{install} to install, {change} to change, {remove} to remove, {unchanged} unchanged."
    );
}

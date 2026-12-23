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
    let state = state::load(state)?;
    let installed = provider.installed()?;
    Ok(check::compute(&config.winget, &installed, &state.winget))
}

pub fn print_plan(actions: &[Action]) {
    let (mut install, mut remove, mut unchanged) = (0, 0, 0);
    for action in actions {
        match action {
            Action::Install(id) => {
                install += 1;
                println!("+ {id}");
            }
            Action::Remove(id) => {
                remove += 1;
                println!("- {id}");
            }
            Action::Unchanged(id) => {
                unchanged += 1;
                println!("= {id}");
            }
        }
    }
    println!("\n{install} to install, {remove} to remove, {unchanged} unchanged.");
}

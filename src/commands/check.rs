use std::path::Path;

use anyhow::Result;

use super::ConfigArg;
use crate::check::{self, Action};
use crate::config;
use crate::providers::Provider;
use crate::providers::winget::Winget;

pub fn run(config: ConfigArg) -> Result<()> {
    let actions = make_plan(&config.path()?, &Winget::new()?)?;
    print_plan(&actions);
    Ok(())
}

pub fn make_plan(config: &Path, provider: &dyn Provider) -> Result<Vec<Action>> {
    let config = config::load(config)?;
    let installed = provider.installed()?;
    Ok(check::compute(&config.winget, &installed))
}

pub fn print_plan(actions: &[Action]) {
    let mut install = 0;
    for action in actions {
        match action {
            Action::Install(id) => {
                install += 1;
                println!("+ {id}");
            }
            Action::Unchanged(id) => println!("= {id}"),
        }
    }
    let unchanged = actions.len() - install;
    println!("\n{install} to install, {unchanged} unchanged.");
}

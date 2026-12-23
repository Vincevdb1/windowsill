use std::collections::HashSet;
use std::io::{self, Write};
use std::path::Path;

use anyhow::{Result, bail};
use clap::Args;

use super::ConfigArg;
use super::check::{make_plan, print_plan};
use crate::check::{self, Action};
use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::state::{self, State};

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
    let to_install: Vec<&str> = actions
        .iter()
        .filter_map(|action| match action {
            Action::Install(id) => Some(id.as_str()),
            _ => None,
        })
        .collect();
    let to_remove: Vec<&str> = actions
        .iter()
        .filter_map(|action| match action {
            Action::Remove(id) => Some(id.as_str()),
            _ => None,
        })
        .collect();
    if to_install.is_empty() && to_remove.is_empty() {
        save_state(&state_path, &actions, &HashSet::new())?;
        println!("Nothing to do.");
        return Ok(());
    }
    if !args.yes && !confirm(&question(to_install.len(), to_remove.len()))? {
        println!("Stopped. Nothing changed.");
        return Ok(());
    }

    let mut failed = HashSet::new();
    for id in &to_install {
        println!("\nInstalling {id}...");
        if let Err(error) = provider.install(id) {
            eprintln!("Failed: {error:#}");
            failed.insert(*id);
        }
    }
    for id in &to_remove {
        println!("\nRemoving {id}...");
        if let Err(error) = provider.remove(id) {
            eprintln!("Failed: {error:#}");
            failed.insert(*id);
        }
    }
    save_state(&state_path, &actions, &failed)?;

    let installed = to_install.iter().filter(|id| !failed.contains(*id)).count();
    let removed = to_remove.iter().filter(|id| !failed.contains(*id)).count();
    println!(
        "\n{installed} installed, {removed} removed, {} failed.",
        failed.len()
    );
    if !failed.is_empty() {
        let mut failed: Vec<&str> = failed.into_iter().collect();
        failed.sort_unstable();
        bail!("cannot install or remove: {}", failed.join(", "));
    }
    Ok(())
}

fn save_state(path: &Path, actions: &[Action], failed: &HashSet<&str>) -> Result<()> {
    State::new(check::managed_after(actions, failed)).save(path)
}

fn question(install: usize, remove: usize) -> String {
    let parts: Vec<String> = [("Install", install), ("remove", remove)]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(verb, count)| format!("{verb} {}", packages(count)))
        .collect();
    let mut text = parts.join(" and ");
    text[..1].make_ascii_uppercase();
    text + "?"
}

fn packages(count: usize) -> String {
    format!("{count} package{}", if count == 1 { "" } else { "s" })
}

fn confirm(question: &str) -> Result<bool> {
    print!("{question} [y/N] ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

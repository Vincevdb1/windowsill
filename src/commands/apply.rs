use std::io::{self, Write};

use anyhow::{Result, bail};
use clap::Args;

use super::ConfigArg;
use super::check::{make_plan, print_plan};
use crate::check::Action;
use crate::providers::Provider;
use crate::providers::winget::Winget;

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
    let actions = make_plan(&args.config.path()?, &provider)?;
    print_plan(&actions);
    let to_install: Vec<&str> = actions
        .iter()
        .filter_map(|action| match action {
            Action::Install(id) => Some(id.as_str()),
            Action::Unchanged(_) => None,
        })
        .collect();
    if to_install.is_empty() {
        println!("Nothing to do.");
        return Ok(());
    }
    if !args.yes
        && !confirm(&format!(
            "Install {} package{}?",
            to_install.len(),
            if to_install.len() == 1 { "" } else { "s" }
        ))?
    {
        println!("Stopped. Nothing changed.");
        return Ok(());
    }

    let mut failed = Vec::new();
    for id in &to_install {
        println!("\nInstalling {id}...");
        if let Err(error) = provider.install(id) {
            eprintln!("Failed: {error:#}");
            failed.push(*id);
        }
    }
    let installed = to_install.len() - failed.len();
    println!("\n{installed} installed, {} failed.", failed.len());
    if !failed.is_empty() {
        bail!("cannot install: {}", failed.join(", "));
    }
    Ok(())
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

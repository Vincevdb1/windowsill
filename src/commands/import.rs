use std::collections::HashSet;

use anyhow::{Context, Result};
use clap::Args;
use inquire::MultiSelect;
use owo_colors::OwoColorize;
use toml_edit::{Array, DocumentMut};

use super::ConfigArg;
use super::provider::ProviderName;
use crate::providers::Provider;
use crate::providers::winget::Winget;
use crate::{config, ui};

#[derive(Args)]
pub struct ImportArgs {
    provider: ProviderName,
    #[command(flatten)]
    config: ConfigArg,
}

pub fn run(args: ImportArgs) -> Result<()> {
    let path = args.config.path()?;
    let config = config::load(&path)?;
    let provider = match args.provider {
        ProviderName::Winget => Winget::new()?,
    };
    let name = args.provider.name();

    let known: HashSet<String> = config
        .winget
        .iter()
        .map(|package| package.id.to_lowercase())
        .collect();
    let ids: Vec<String> = provider
        .import()?
        .into_iter()
        .filter(|id| !known.contains(&id.to_lowercase()))
        .collect();
    if ids.is_empty() {
        ui::success(format!(
            "All installed {name} packages are already in the config."
        ));
        return Ok(());
    }

    let selected = MultiSelect::new("Select packages to add:", ids)
        .with_page_size(15)
        .prompt_skippable()?
        .unwrap_or_default();
    if selected.is_empty() {
        ui::info("Nothing added.");
        return Ok(());
    }

    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("cannot read config file {}", path.display()))?;
    let mut document: DocumentMut = text
        .parse()
        .with_context(|| format!("invalid config file {}", path.display()))?;
    let array = document
        .entry(name)
        .or_insert(Array::new().into())
        .as_array_mut()
        .with_context(|| format!("{name} in {} is not a list", path.display()))?;
    for id in &selected {
        array.push(id.as_str());
    }
    std::fs::write(&path, document.to_string())
        .with_context(|| format!("cannot write config file {}", path.display()))?;

    ui::success(format!(
        "Added {} packages to {}",
        selected.len().bold(),
        path.display().underline()
    ));
    ui::info(format!(
        "Run {} to start managing them.",
        "sill apply".cyan()
    ));
    Ok(())
}

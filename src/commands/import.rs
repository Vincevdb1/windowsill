use std::collections::HashSet;
use std::fmt;

use anyhow::{Context, Result};
use clap::Args;
use inquire::MultiSelect;
use owo_colors::OwoColorize;
use toml_edit::{Array, DocumentMut, Value};

use super::ConfigArg;
use super::provider::ensure;
use crate::providers::ProviderName;
use crate::{config, ui};

#[derive(Args)]
pub struct ImportArgs {
    provider: ProviderName,
    #[command(flatten)]
    config: ConfigArg,
}

struct Item {
    id: String,
    name: Option<String>,
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.name {
            Some(name) => write!(f, "{name} ({})", self.id),
            None => f.write_str(&self.id),
        }
    }
}

pub fn run(args: ImportArgs) -> Result<()> {
    let path = args.config.path()?;
    let config = config::load(&path)?;
    let provider = ensure(args.provider, false)?;
    let name = args.provider.name();

    let known: HashSet<String> = config
        .packages
        .get(&args.provider)
        .into_iter()
        .flatten()
        .map(|package| package.id.to_lowercase())
        .collect();
    let items: Vec<Item> = provider
        .import()?
        .into_iter()
        .filter(|id| !known.contains(&id.to_lowercase()))
        .map(|id| Item {
            name: provider.display_name(&id),
            id,
        })
        .collect();
    if items.is_empty() {
        ui::success(format!(
            "All installed {name} packages are already in the config."
        ));
        return Ok(());
    }

    let selected = MultiSelect::new("Select packages to add:", items)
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
    for item in &selected {
        push(array, item);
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

/// Add the ID on its own line, with the name as a comment.
fn push(array: &mut Array, item: &Item) {
    // Comments after the last ID are in its suffix, or in `trailing` when a comma follows the ID.
    let mut before = String::new();
    if let Some(last) = array.iter_mut().last() {
        let decor = last.decor_mut();
        before.extend(decor.suffix().and_then(|suffix| suffix.as_str()));
        decor.set_suffix("");
    }
    before.extend(array.trailing().as_str());
    let prefix = format!("{}\n  ", before.trim_end());
    array.push_formatted(Value::from(item.id.as_str()).decorated(prefix, ""));
    array.set_trailing_comma(true);
    array.set_trailing(match &item.name {
        Some(name) => format!(" # {name}\n"),
        None => "\n".into(),
    });
}

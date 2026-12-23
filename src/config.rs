//! Parse and validate `windowsill.toml`. No Windows calls.

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// The only config version that v0.1 accepts.
pub const SUPPORTED_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    #[serde(default)]
    pub winget: Vec<String>,
}

pub const TEMPLATE: &str = r#"
# windowsill config: sill makes this machine match this file.
version = 1

# winget package IDs to install. Find an ID with `winget search <name>`.
# Example: winget = ["Git.Git", "Microsoft.PowerToys"]
winget = []
"#
.trim_ascii_start();

pub fn create_if_missing(path: &Path) -> Result<bool> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("cannot create folder {}", dir.display()))?;
    }
    std::fs::write(path, TEMPLATE)
        .with_context(|| format!("cannot write config file {}", path.display()))?;
    Ok(true)
}

/// Read the file at `path`, parse it, and check `version`.
pub fn load(path: &Path) -> Result<Config> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read config file {}", path.display()))?;
    let config: Config =
        toml::from_str(&text).with_context(|| format!("invalid config file {}", path.display()))?;
    if config.version != SUPPORTED_VERSION {
        bail!(
            "{}: version {} is not supported (supported: {SUPPORTED_VERSION})",
            path.display(),
            config.version
        );
    }
    let errors: Vec<String> = config
        .winget
        .iter()
        .filter_map(|id| {
            check_winget_id(id)
                .err()
                .map(|reason| format!("  {id:?}: {reason}"))
        })
        .collect();
    if !errors.is_empty() {
        bail!(
            "{}: invalid winget package IDs:\n{}",
            path.display(),
            errors.join("\n")
        );
    }
    Ok(config)
}

fn check_winget_id(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("the ID is empty".into());
    }
    if id.len() > 128 {
        return Err("the ID is longer than 128 characters".into());
    }
    if let Some(c) = id
        .chars()
        .find(|&c| c.is_whitespace() || c.is_control() || r#"\/:*?"<>|"#.contains(c))
    {
        return Err(format!("the ID contains {c:?}"));
    }
    let segments: Vec<&str> = id.split('.').collect();
    if segments.len() > 8 {
        return Err("the ID has more than 8 parts".into());
    }
    if segments.iter().any(|segment| segment.is_empty()) {
        return Err("the ID has an empty part between dots".into());
    }
    if segments.iter().any(|segment| segment.chars().count() > 32) {
        return Err("a part of the ID is longer than 32 characters".into());
    }
    Ok(())
}

//! Parse and validate `windowsill.toml`. No Windows calls.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::providers::ProviderName;

/// The only config version that v0.1 accepts.
pub const SUPPORTED_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub version: u32,
    #[serde(flatten)]
    pub packages: BTreeMap<ProviderName, Vec<Package>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(from = "PackageEntry")]
pub struct Package {
    pub id: String,
    pub version: Option<String>,
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "a package ID, or { id = \"<ID>\", version = \"<version>\" }"
)]
enum PackageEntry {
    Id(String),
    Pinned(PinnedEntry),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinnedEntry {
    id: String,
    version: String,
}

impl From<PackageEntry> for Package {
    fn from(entry: PackageEntry) -> Self {
        match entry {
            PackageEntry::Id(id) => Self { id, version: None },
            PackageEntry::Pinned(PinnedEntry { id, version }) => Self {
                id,
                version: Some(version),
            },
        }
    }
}

pub const TEMPLATE: &str = r#"
# windowsill config: sill makes this machine match this file.
version = 1

# winget package IDs to install. Find an ID with `winget search <name>`.
# Example: winget = ["Git.Git", "Microsoft.PowerToys"]
# Pin a version: { id = "Git.Git", version = "2.47.1" }
winget = []

# Microsoft Store apps to install. Find an ID with `winget search <name> --source msstore`.
# Example: msstore = ["9NCBCSZSJRSB"]
# msstore = []

# scoop apps to install, as "app" or "bucket/app". Find one with `scoop search <name>`.
# Example: scoop = ["git", "extras/vlc"]
# scoop = []

# Crates to install from crates.io. Find one with `cargo search <name>`.
# Example: cargo = ["ripgrep", "cargo-nextest"]
# cargo = []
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
    for (&name, packages) in &config.packages {
        let mut seen = HashSet::new();
        let errors: Vec<String> = packages
            .iter()
            .filter_map(|package| {
                let id = &package.id;
                let reason = if !seen.insert(id.as_str()) {
                    Err("the ID is in the list more than once".into())
                } else if package.version.as_deref() == Some("") {
                    Err("the version is empty".into())
                } else {
                    name.check_id(id)
                };
                reason.err().map(|reason| format!("  {id:?}: {reason}"))
            })
            .collect();
        if !errors.is_empty() {
            bail!(
                "{}: invalid {} packages:\n{}",
                path.display(),
                name.name(),
                errors.join("\n")
            );
        }
    }
    Ok(config)
}

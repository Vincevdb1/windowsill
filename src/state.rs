use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::providers::ProviderName;

const VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
pub struct State {
    pub version: u32,
    /// The package IDs that sill installed or adopted, and so can remove.
    #[serde(flatten)]
    pub managed: BTreeMap<ProviderName, BTreeSet<String>>,
}

impl State {
    pub fn new(managed: BTreeMap<ProviderName, BTreeSet<String>>) -> Self {
        Self {
            version: VERSION,
            managed,
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("cannot create folder {}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(self)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)
            .with_context(|| format!("cannot write state file {}", tmp.display()))?;
        std::fs::rename(&tmp, path)
            .with_context(|| format!("cannot write state file {}", path.display()))
    }
}

pub fn path() -> Result<PathBuf> {
    let dir = dirs::data_local_dir().context("cannot find the %LOCALAPPDATA% folder")?;
    Ok(dir.join("windowsill").join("state.json"))
}

/// A damaged file is an error: an empty state would forget packages to remove.
pub fn load(path: &Path) -> Result<State> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(State::new(BTreeMap::new()));
        }
        Err(error) => {
            return Err(error)
                .with_context(|| format!("cannot read state file {}", path.display()));
        }
    };
    let state: State = serde_json::from_str(&text)
        .with_context(|| format!("invalid state file {}", path.display()))?;
    if state.version != VERSION {
        bail!(
            "{}: version {} is not supported (supported: {VERSION})",
            path.display(),
            state.version
        );
    }
    Ok(state)
}

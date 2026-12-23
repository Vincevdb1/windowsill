//! Compare the desired packages with the installed packages. Pure: no I/O.

use std::collections::{BTreeSet, HashSet};

use crate::config::Package;
use crate::providers::Installed;

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// The package is in the config but not installed.
    Install {
        id: String,
        version: Option<String>,
    },
    Change {
        id: String,
        from: String,
        to: String,
    },
    /// The package is in the config and already installed.
    Unchanged(String),
    Remove(String),
}

impl Action {
    pub fn id(&self) -> &str {
        match self {
            Self::Install { id, .. } | Self::Change { id, .. } => id,
            Self::Unchanged(id) | Self::Remove(id) => id,
        }
    }
}

pub fn compute(
    desired: &[Package],
    installed: &Installed,
    managed: &BTreeSet<String>,
) -> Vec<Action> {
    let wanted: HashSet<String> = desired.iter().map(|p| p.id.to_lowercase()).collect();
    let changes = desired.iter().map(|package| {
        let id = package.id.clone();
        match (installed.get(&id), &package.version) {
            (None, version) => Action::Install {
                id,
                version: version.clone(),
            },
            (Some(now), Some(pinned)) if !same_version(now, pinned) => Action::Change {
                id,
                from: now.clone(),
                to: pinned.clone(),
            },
            (Some(_), _) => Action::Unchanged(id),
        }
    });
    let removals = managed
        .iter()
        .filter(|id| !wanted.contains(&id.to_lowercase()) && installed.contains(id))
        .map(|id| Action::Remove(id.clone()));
    changes.chain(removals).collect()
}

pub fn managed_after(actions: &[Action], failed: &HashSet<&str>) -> BTreeSet<String> {
    actions
        .iter()
        .filter(|action| match action {
            Action::Unchanged(_) | Action::Change { .. } => true,
            Action::Install { id, .. } => !failed.contains(id.as_str()),
            Action::Remove(id) => failed.contains(id.as_str()),
        })
        .map(|action| action.id().to_string())
        .collect()
}

/// winget reports `0.86.0.0` for a package that the config pins as `0.86.0`.
fn same_version(a: &str, b: &str) -> bool {
    a.trim_end_matches(".0") == b.trim_end_matches(".0")
}

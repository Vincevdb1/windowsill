//! Compare the desired packages with the installed packages. Pure: no I/O.

use std::collections::{BTreeSet, HashSet};

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// The package is in the config but not installed.
    Install(String),
    /// The package is in the config and already installed.
    Unchanged(String),
    Remove(String),
}

pub fn compute(
    desired: &[String],
    installed: &HashSet<String>,
    managed: &BTreeSet<String>,
) -> Vec<Action> {
    let keep: HashSet<&String> = desired.iter().collect();
    let changes = desired.iter().map(|id| {
        if installed.contains(id) {
            Action::Unchanged(id.clone())
        } else {
            Action::Install(id.clone())
        }
    });
    let removals = managed
        .iter()
        .filter(|id| !keep.contains(id) && installed.contains(*id))
        .map(|id| Action::Remove(id.clone()));
    changes.chain(removals).collect()
}

pub fn managed_after(actions: &[Action], failed: &HashSet<&str>) -> BTreeSet<String> {
    actions
        .iter()
        .filter_map(|action| match action {
            Action::Unchanged(id) => Some(id),
            Action::Install(id) if !failed.contains(id.as_str()) => Some(id),
            Action::Remove(id) if failed.contains(id.as_str()) => Some(id),
            Action::Install(_) | Action::Remove(_) => None,
        })
        .cloned()
        .collect()
}

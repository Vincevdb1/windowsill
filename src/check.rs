//! Compare the desired packages with the installed packages. Pure: no I/O.

use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// The package is in the config but not installed.
    Install(String),
    /// The package is in the config and already installed.
    Unchanged(String),
}

/// Make the list of actions, in the order of `desired`.
pub fn compute(desired: &[String], installed: &HashSet<String>) -> Vec<Action> {
    desired
        .iter()
        .map(|id| {
            if installed.contains(id) {
                Action::Unchanged(id.clone())
            } else {
                Action::Install(id.clone())
            }
        })
        .collect()
}

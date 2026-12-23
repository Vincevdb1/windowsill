pub mod winget;

use std::collections::HashMap;

use anyhow::Result;

pub trait Provider {
    fn new() -> Result<Self>
    where
        Self: Sized;

    fn is_available() -> bool
    where
        Self: Sized;

    fn install_tool() -> Result<()>
    where
        Self: Sized;

    fn installed(&self) -> Result<Installed>;

    /// Installed package IDs that the config can use, with their original case.
    fn import(&self) -> Result<Vec<String>>;

    /// Install one package by its ID.
    fn install(&self, id: &str, version: Option<&str>) -> Result<()>;

    fn latest(&self, id: &str) -> Result<String>;

    fn update(&self, id: &str) -> Result<bool>;

    fn remove(&self, id: &str) -> Result<()>;
}

/// Installed package versions. winget package IDs are case-insensitive.
pub struct Installed(HashMap<String, String>);

impl Installed {
    pub fn new(versions: impl IntoIterator<Item = (String, String)>) -> Self {
        Self(
            versions
                .into_iter()
                .map(|(id, version)| (id.to_lowercase(), version))
                .collect(),
        )
    }

    pub fn get(&self, id: &str) -> Option<&String> {
        self.0.get(&id.to_lowercase())
    }

    pub fn contains(&self, id: &str) -> bool {
        self.get(id).is_some()
    }
}

pub mod cargo;
pub mod scoop;
pub mod winget;

use std::collections::HashMap;

use anyhow::Result;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use cargo::Cargo;
use scoop::Scoop;
use winget::Winget;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderName {
    Winget,
    Scoop,
    Cargo,
}

impl ProviderName {
    pub fn name(self) -> &'static str {
        match self {
            Self::Winget => "winget",
            Self::Scoop => "scoop",
            Self::Cargo => "cargo",
        }
    }

    pub fn is_available(self) -> bool {
        match self {
            Self::Winget => Winget::is_available(),
            Self::Scoop => Scoop::is_available(),
            Self::Cargo => Cargo::is_available(),
        }
    }

    pub fn install_tool(self) -> Result<()> {
        match self {
            Self::Winget => Winget::install_tool(),
            Self::Scoop => Scoop::install_tool(),
            Self::Cargo => Cargo::install_tool(),
        }
    }

    pub fn create(self) -> Result<Box<dyn Provider>> {
        Ok(match self {
            Self::Winget => Box::new(Winget::new()?),
            Self::Scoop => Box::new(Scoop::new()?),
            Self::Cargo => Box::new(Cargo::new()?),
        })
    }

    pub fn check_id(self, id: &str) -> Result<(), String> {
        match self {
            Self::Winget => winget::check_id(id),
            Self::Scoop => scoop::check_id(id),
            Self::Cargo => cargo::check_id(id),
        }
    }
}

pub trait Provider {
    fn installed(&self) -> Result<Installed>;

    /// Installed package IDs that the config can use, with their original case.
    fn import(&self) -> Result<Vec<String>>;

    /// Install one package by its ID.
    fn install(&self, id: &str, version: Option<&str>) -> Result<()>;

    /// Get the newest package data before `latest`.
    fn refresh(&self) -> Result<()> {
        Ok(())
    }

    fn latest(&self, id: &str) -> Result<String>;

    fn update(&self, id: &str) -> Result<bool>;

    fn remove(&self, id: &str) -> Result<()>;
}

/// Installed package versions. Package IDs are case-insensitive.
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

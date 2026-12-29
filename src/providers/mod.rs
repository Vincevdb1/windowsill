pub mod cargo;
pub mod scoop;
pub mod winget;

use std::collections::HashMap;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use cargo::Cargo;
use scoop::Scoop;
use winget::Winget;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderName {
    Winget,
    Msstore,
    Scoop,
    Cargo,
}

impl ProviderName {
    pub fn name(self) -> &'static str {
        match self {
            Self::Winget => "winget",
            Self::Msstore => "msstore",
            Self::Scoop => "scoop",
            Self::Cargo => "cargo",
        }
    }

    pub fn is_available(self) -> bool {
        match self {
            Self::Winget | Self::Msstore => Winget::is_available(),
            Self::Scoop => Scoop::is_available(),
            Self::Cargo => Cargo::is_available(),
        }
    }

    pub fn install_tool(self) -> Result<()> {
        match self {
            Self::Winget | Self::Msstore => Winget::install_tool(),
            Self::Scoop => Scoop::install_tool(),
            Self::Cargo => Cargo::install_tool(),
        }
    }

    pub fn create(self) -> Result<Box<dyn Provider>> {
        Ok(match self {
            Self::Winget | Self::Msstore => Box::new(Winget::new(self.name())?),
            Self::Scoop => Box::new(Scoop::new()?),
            Self::Cargo => Box::new(Cargo::new()?),
        })
    }

    pub fn check_id(self, id: &str) -> Result<(), String> {
        match self {
            Self::Winget => winget::check_id(id),
            Self::Msstore => winget::check_store_id(id),
            Self::Scoop => scoop::check_id(id),
            Self::Cargo => cargo::check_id(id),
        }
    }
}

const READ_ENV: &str = r#"
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
@{
    path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')
    user = [Environment]::GetEnvironmentVariables('User')
} | ConvertTo-Json
"#;

#[derive(Deserialize)]
struct RegistryEnv {
    path: String,
    user: HashMap<String, String>,
}

/// A new tool changes PATH and other variables only for new processes, so read them again.
/// Variables that this process already has keep their value.
pub fn refresh_env() -> Result<()> {
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", READ_ENV])
        .stderr(Stdio::inherit())
        .output()
        .context("cannot run powershell.exe")?;
    if !output.status.success() {
        bail!("cannot read the environment variables");
    }
    let env: RegistryEnv =
        serde_json::from_slice(&output.stdout).context("invalid environment JSON")?;
    let path = format!("{};{}", std::env::var("PATH").unwrap_or_default(), env.path);
    // SAFETY: `set_var` is always safe on Windows.
    unsafe {
        std::env::set_var("PATH", path);
        for (name, value) in env.user {
            if std::env::var_os(&name).is_none() {
                std::env::set_var(name, value);
            }
        }
    }
    Ok(())
}

pub trait Provider {
    fn installed(&self) -> Result<Installed>;

    /// Installed package IDs that the config can use, with their original case.
    fn import(&self) -> Result<Vec<String>>;

    /// The display name, for a provider with unreadable IDs.
    fn display_name(&self, _id: &str) -> Option<String> {
        None
    }

    /// Install one package by its ID.
    fn install(&self, id: &str, version: Option<&str>) -> Result<()>;

    /// Get the newest package data before `latest`. Returns a note for the provider title.
    fn refresh(&self) -> Result<Option<&'static str>> {
        Ok(None)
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

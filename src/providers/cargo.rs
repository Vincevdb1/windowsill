use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use inquire::Select;

use super::scoop::Scoop;
use super::winget::Winget;
use super::{Installed, Provider, refresh_env};

pub struct Cargo {
    _checked: (),
}

impl Cargo {
    pub fn new() -> Result<Self> {
        if !Self::is_available() {
            bail!("cargo is not available. Run `sill provider install cargo`");
        }
        Ok(Self { _checked: () })
    }

    pub fn is_available() -> bool {
        cargo()
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    pub fn install_tool() -> Result<()> {
        match Select::new("Install cargo with:", vec!["winget", "scoop"]).prompt()? {
            "winget" => {
                if !Winget::is_available() {
                    Winget::install_tool()?;
                }
                Winget::new("winget")?.install("Rustlang.Rust.MSVC", None)?;
            }
            _ => {
                if !Scoop::is_available() {
                    Scoop::install_tool()?;
                }
                Scoop::new()?.install("rust", None)?;
            }
        }
        refresh_env()?;
        if !Self::is_available() {
            bail!(
                "cargo is installed, but `cargo --version` fails. Open a new terminal and try again"
            );
        }
        Ok(())
    }
}

impl Provider for Cargo {
    fn installed(&self) -> Result<Installed> {
        Ok(Installed::new(
            list()?.into_iter().map(|krate| (krate.name, krate.version)),
        ))
    }

    fn import(&self) -> Result<Vec<String>> {
        Ok(list()?
            .into_iter()
            .filter(|krate| krate.from_crates_io)
            .map(|krate| krate.name)
            .collect())
    }

    fn install(&self, id: &str, version: Option<&str>) -> Result<()> {
        let spec = match version {
            Some(version) => format!("{id}@{version}"),
            None => id.to_string(),
        };
        run("install", cargo().args(["install", "--locked", &spec]))
    }

    fn latest(&self, id: &str) -> Result<String> {
        let output = cargo()
            .args(["info", "--quiet", id])
            .stderr(Stdio::inherit())
            .output()
            .context("cannot run cargo. Is it installed?")?;
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|line| line.strip_prefix("version: "))
            .and_then(|version| version.split_whitespace().next())
            .map(str::to_string)
            .with_context(|| format!("cannot read the latest version of {id}"))
    }

    fn update(&self, id: &str) -> Result<bool> {
        self.install(id, None)?;
        Ok(true)
    }

    fn remove(&self, id: &str) -> Result<()> {
        run("uninstall", cargo().args(["uninstall", id]))
    }
}

pub fn check_id(id: &str) -> Result<(), String> {
    if !id.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err("the ID does not start with a letter".into());
    }
    if let Some(c) = id
        .chars()
        .find(|&c| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
    {
        return Err(format!("the ID contains {c:?}"));
    }
    Ok(())
}

/// The temp folder keeps cargo away from a project's `Cargo.toml` and `.cargo/config.toml`.
fn cargo() -> Command {
    let mut command = Command::new("cargo");
    command.current_dir(std::env::temp_dir());
    command
}

struct Crate {
    name: String,
    version: String,
    from_crates_io: bool,
}

/// Each crate is a line `<name> v<version>:`, then its binaries on indented lines.
/// A crate from another source is `<name> v<version> (<source>):`.
fn list() -> Result<Vec<Crate>> {
    let output = cargo()
        .args(["install", "--list"])
        .stderr(Stdio::inherit())
        .output()
        .context("cannot run cargo. Is it installed?")?;
    if !output.status.success() {
        bail!("cargo install --list failed with {}", output.status);
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| {
            let (name, rest) = line.trim_end_matches(':').split_once(" v")?;
            let (version, source) = rest.split_once(' ').unwrap_or((rest, ""));
            Some(Crate {
                name: name.to_string(),
                version: version.to_string(),
                from_crates_io: source.is_empty(),
            })
        })
        .collect())
}

fn run(what: &str, command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .context("cannot run cargo. Is it installed?")?;
    if !status.success() {
        bail!("cargo {what} failed with {status}");
    }
    Ok(())
}

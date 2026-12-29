use std::io::Write;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use super::{Installed, Provider, refresh_env};

const BOOTSTRAP: &str = "irm get.scoop.sh | iex";

pub struct Scoop {
    _checked: (),
}

impl Scoop {
    pub fn new() -> Result<Self> {
        if !Self::is_available() {
            bail!("scoop is not available. Run `sill provider install scoop`");
        }
        Ok(Self { _checked: () })
    }

    pub fn is_available() -> bool {
        scoop()
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    pub fn install_tool() -> Result<()> {
        let status = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                BOOTSTRAP,
            ])
            .status()
            .context("cannot run powershell.exe")?;
        if !status.success() {
            bail!("scoop install failed");
        }
        refresh_env()?;
        if !Self::is_available() {
            bail!(
                "scoop is installed, but `scoop --version` fails. Open a new terminal and try again"
            );
        }
        Ok(())
    }
}

impl Provider for Scoop {
    fn installed(&self) -> Result<Installed> {
        Ok(Installed::new(export()?.apps.into_iter().flat_map(|app| {
            [
                (format!("{}/{}", app.source, app.name), app.version.clone()),
                (app.name, app.version),
            ]
        })))
    }

    fn import(&self) -> Result<Vec<String>> {
        let mut ids: Vec<String> = export()?
            .apps
            .into_iter()
            .map(|app| {
                if app.source == "main" {
                    app.name
                } else {
                    format!("{}/{}", app.source, app.name)
                }
            })
            .collect();
        ids.sort_unstable_by_key(|id| id.to_lowercase());
        Ok(ids)
    }

    fn install(&self, id: &str, version: Option<&str>) -> Result<()> {
        let export = export()?;
        if let Some((bucket, _)) = id.split_once('/')
            && !export
                .buckets
                .iter()
                .any(|known| known.name.eq_ignore_ascii_case(bucket))
        {
            run("bucket add", scoop().args(["bucket", "add", bucket]))?;
        }
        let Some(version) = version else {
            return run("install", scoop().args(["install", id]));
        };
        // scoop does not install a second version over an installed app.
        if export
            .apps
            .iter()
            .any(|installed| installed.name.eq_ignore_ascii_case(app(id)))
        {
            self.remove(id)?;
        }
        run(
            "install",
            scoop().args(["install", &format!("{id}@{version}")]),
        )
    }

    fn refresh(&self) -> Result<Option<&'static str>> {
        // `scoop update` writes a line for each bucket, so show its output only on failure.
        let output = scoop()
            .arg("update")
            .output()
            .context("cannot run scoop. Is it installed?")?;
        if !output.status.success() {
            std::io::stderr().write_all(&output.stdout)?;
            std::io::stderr().write_all(&output.stderr)?;
            bail!("scoop update failed with {}", output.status);
        }
        Ok(Some("Scoop was updated successfully!"))
    }

    fn latest(&self, id: &str) -> Result<String> {
        let output = scoop()
            .args(["info", id])
            .stderr(Stdio::inherit())
            .output()
            .context("cannot run scoop. Is it installed?")?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .filter(|line| line.starts_with("Version"))
            .find_map(|line| line.split_once(':'))
            .and_then(|(_, version)| match version.split_once("(Update to ") {
                // An outdated app shows `<installed> (Update to <latest> available)`.
                Some((_, update)) => update.split_whitespace().next(),
                None => Some(version.trim()),
            })
            .map(str::to_string)
            .with_context(|| format!("cannot read the latest version of {id}"))
    }

    fn update(&self, id: &str) -> Result<bool> {
        run("update", scoop().args(["update", app(id)]))?;
        Ok(true)
    }

    fn remove(&self, id: &str) -> Result<()> {
        run("uninstall", scoop().args(["uninstall", app(id)]))
    }
}

pub fn check_id(id: &str) -> Result<(), String> {
    if let Some(c) = id.chars().find(|c| c.is_whitespace() || c.is_control()) {
        return Err(format!("the ID contains {c:?}"));
    }
    let parts: Vec<&str> = id.split('/').collect();
    if parts.len() > 2 {
        return Err("the ID has more than one '/'".into());
    }
    if parts.iter().any(|part| part.is_empty()) {
        return Err("the ID or a part of it is empty".into());
    }
    Ok(())
}

fn app(id: &str) -> &str {
    id.rsplit('/').next().unwrap_or(id)
}

/// scoop is a `.cmd` shim, and `Command` finds only `.exe` files without an extension.
/// `NO_COLOR` stops PowerShell 7 from coloring the labels of `scoop info`.
/// cmd.exe cannot start in a UNC folder, such as a WSL path.
fn scoop() -> Command {
    let mut command = Command::new("scoop.cmd");
    command
        .env("NO_COLOR", "1")
        .current_dir(std::env::temp_dir());
    command
}

fn export() -> Result<Export> {
    let output = scoop()
        .arg("export")
        .stderr(Stdio::inherit())
        .output()
        .context("cannot run scoop. Is it installed?")?;
    if !output.status.success() {
        bail!("scoop export failed with {}", output.status);
    }
    serde_json::from_slice(&output.stdout).context("invalid scoop export JSON")
}

fn run(what: &str, command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .context("cannot run scoop. Is it installed?")?;
    if !status.success() {
        bail!("scoop {what} failed with {status}");
    }
    Ok(())
}

#[derive(Deserialize)]
struct Export {
    #[serde(default)]
    buckets: Vec<Bucket>,
    #[serde(default)]
    apps: Vec<App>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Bucket {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct App {
    name: String,
    version: String,
    source: String,
}

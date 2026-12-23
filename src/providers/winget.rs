use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use super::{Installed, Provider, refresh_env};

const UPDATE_NOT_APPLICABLE: u32 = 0x8A15_002B;
const PACKAGE_ALREADY_INSTALLED: u32 = 0x8A15_0061;
const NO_PACKAGE_FOUND: u32 = 0x8A15_0014;

const STORE_URL: &str = "https://apps.microsoft.com/detail/9NBLGGH4NNS1";

const BOOTSTRAP: &str = r#"
$ErrorActionPreference = 'Stop'
Write-Host '[1/3] Installing the NuGet package provider...'
Install-PackageProvider -Name NuGet -Force -Scope CurrentUser | Out-Null
Write-Host '[2/3] Installing the Microsoft.WinGet.Client module...'
Install-Module -Name Microsoft.WinGet.Client -Repository PSGallery -Force -Scope CurrentUser
Write-Host '[3/3] Installing winget...'
Repair-WinGetPackageManager -Latest -Force
"#;

const NON_INTERACTIVE: &[&str] = &["--disable-interactivity", "--accept-source-agreements"];

/// One winget source: `winget` or `msstore`.
pub struct Winget {
    source: &'static str,
}

impl Winget {
    pub fn new(source: &'static str) -> Result<Self> {
        if !Self::is_available() {
            bail!(
                "winget is not available. Run `sill provider install winget`, \
                 or install App Installer from {STORE_URL}"
            );
        }
        Ok(Self { source })
    }

    pub fn is_available() -> bool {
        Command::new("winget")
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
            bail!("winget install failed. Install App Installer from {STORE_URL}");
        }
        refresh_env()?;
        if !Self::is_available() {
            bail!(
                "winget is installed, but `winget --version` fails. Open a new terminal and try again"
            );
        }
        Ok(())
    }

    fn show(&self, id: &str) -> Result<String> {
        let output = Command::new("winget")
            .args([
                "show",
                "--id",
                id,
                "--exact",
                "--source",
                self.source,
                "--output-locale",
                "en-US",
            ])
            .args(NON_INTERACTIVE)
            .stderr(Stdio::inherit())
            .output()
            .context("cannot run winget. Is it installed?")?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

impl Provider for Winget {
    fn installed(&self) -> Result<Installed> {
        Ok(Installed::new(
            export(self.source)?
                .sources
                .into_iter()
                .flat_map(|source| source.packages)
                .map(|package| (package.package_identifier, package.version)),
        ))
    }

    fn import(&self) -> Result<Vec<String>> {
        let mut ids: Vec<String> = export(self.source)?
            .sources
            .into_iter()
            .flat_map(|source| source.packages)
            .map(|package| package.package_identifier)
            .collect();
        ids.sort_unstable_by_key(|id| id.to_lowercase());
        Ok(ids)
    }

    fn display_name(&self, id: &str) -> Option<String> {
        if self.source != "msstore" {
            return None;
        }
        // The first line is `Found <name> [<ID>]`.
        let text = self.show(id).ok()?;
        let line = text
            .lines()
            .find_map(|line| line.trim().strip_prefix("Found "))?;
        Some(line.rsplit_once(" [")?.0.to_string())
    }

    fn install(&self, id: &str, version: Option<&str>) -> Result<()> {
        let mut command = Command::new("winget");
        command
            .args([
                "install",
                "--id",
                id,
                "--exact",
                "--source",
                self.source,
                "--silent",
                "--accept-package-agreements",
            ])
            .args(NON_INTERACTIVE);
        if let Some(version) = version {
            command.args(["--version", version, "--force"]);
        }
        let code = run(&mut command)?;
        if code == PACKAGE_ALREADY_INSTALLED {
            return Ok(());
        }
        if code == NO_PACKAGE_FOUND {
            bail!(
                "no {0} package has the ID {id}. Find the ID with `winget search <name> --source {0}`",
                self.source
            );
        }
        check(&format!("winget install {id}"), code)
    }

    fn latest(&self, id: &str) -> Result<String> {
        let text = self.show(id)?;
        text.lines()
            .find_map(|line| line.trim().strip_prefix("Version: "))
            .map(|version| version.trim().to_string())
            .with_context(|| format!("cannot read the latest version of {id}"))
    }

    fn update(&self, id: &str) -> Result<bool> {
        let code = run(Command::new("winget")
            .args([
                "upgrade",
                "--id",
                id,
                "--exact",
                "--source",
                self.source,
                "--silent",
                "--accept-package-agreements",
            ])
            .args(NON_INTERACTIVE))?;
        if code == UPDATE_NOT_APPLICABLE {
            return Ok(false);
        }
        check(&format!("winget upgrade {id}"), code)?;
        Ok(true)
    }

    fn remove(&self, id: &str) -> Result<()> {
        let code = run(Command::new("winget")
            .args(["uninstall", "--id", id, "--exact", "--silent"])
            .args(NON_INTERACTIVE))?;
        check(&format!("winget uninstall {id}"), code)
    }
}

pub fn check_id(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("the ID is empty".into());
    }
    if id.len() > 128 {
        return Err("the ID is longer than 128 characters".into());
    }
    if let Some(c) = id
        .chars()
        .find(|&c| c.is_whitespace() || c.is_control() || r#"\/:*?"<>|"#.contains(c))
    {
        return Err(format!("the ID contains {c:?}"));
    }
    let segments: Vec<&str> = id.split('.').collect();
    if segments.len() > 8 {
        return Err("the ID has more than 8 parts".into());
    }
    if segments.iter().any(|segment| segment.is_empty()) {
        return Err("the ID has an empty part between dots".into());
    }
    if segments.iter().any(|segment| segment.chars().count() > 32) {
        return Err("a part of the ID is longer than 32 characters".into());
    }
    Ok(())
}

pub fn check_store_id(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("the ID is empty".into());
    }
    if let Some(c) = id.chars().find(|c| !c.is_ascii_alphanumeric()) {
        return Err(format!("the ID contains {c:?}"));
    }
    Ok(())
}

/// Run `winget export -o <tmp>.json` and read the JSON.
/// Never parse the `winget list` table: it truncates names and columns.
fn export(source: &str) -> Result<Export> {
    let path = std::env::temp_dir().join(format!("sill-winget-{}.json", std::process::id()));
    let result = run(Command::new("winget")
        .arg("export")
        .arg("-o")
        .arg(&path)
        .args(["--include-versions", "--source", source])
        .args(NON_INTERACTIVE)
        .stdout(Stdio::null()));
    let text = std::fs::read_to_string(&path);
    let _ = std::fs::remove_file(&path);
    check("winget export", result?)?;
    let text = text.with_context(|| format!("cannot read {}", path.display()))?;
    serde_json::from_str(&text).context("invalid winget export JSON")
}

fn run(command: &mut Command) -> Result<u32> {
    let status = command
        .status()
        .context("cannot run winget. Is it installed?")?;
    Ok(status
        .code()
        .context("winget stopped without an exit code")? as u32)
}

fn check(what: &str, code: u32) -> Result<()> {
    if code != 0 {
        bail!("{what} failed with exit code 0x{code:08X}");
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Export {
    #[serde(default)]
    sources: Vec<Source>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Source {
    #[serde(default)]
    packages: Vec<Package>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Package {
    package_identifier: String,
    #[serde(default)]
    version: String,
}

# windowsill

![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-0078D6?logo=data:image/svg%2bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI+PHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0wIDBoMTF2MTFIMHpNMTMgMGgxMXYxMUgxM3pNMCAxM2gxMXYxMUgwek0xMyAxM2gxMXYxMUgxM3oiLz48L3N2Zz4=)

windowsill is a declarative package manager for Windows: the software on a machine is described in one TOML file. `sill` reads the file and installs, pins, or removes packages until the machine matches it.

Setting up Windows usually means a pile of installers spread over winget, the Microsoft Store, scoop, and others. Nothing keeps a record of what you actually put on the machine. A reinstall or a new laptop turns into an afternoon of remembering. Install scripts help a bit, but they only add things. Remove a line and the app stays installed, so the script and the machine drift apart.

windowsill treats the file as the source of truth instead. Add a package and it gets installed. Pin a version and it stays there. Delete a line and it gets uninstalled. Copy the file to another machine, run `sill apply`, and you get the same setup.

The idea comes from Nix, but this is nowhere near as strict. sill drives the package managers Windows already has, so it can't lock down every dependency or make two machines byte-for-byte identical. Unpinned packages move to whatever version is current, and anything installed outside the config is none of sill's business. It keeps the list of what you have under control, not the exact bits.
## Config

The config lives at `%LOCALAPPDATA%\windowsill\windowsill.toml`. sill creates it from a commented template if it's missing. Use `--config <path>` or `SILL_CONFIG` to point somewhere else.

```toml
version = 1

winget = ["Git.Git", { id = "Microsoft.PowerToys", version = "0.86.0" }]
msstore = ["9NCBCSZSJRSB"]
scoop = ["extras/vlc"]
cargo = ["ripgrep"]
```

A plain ID installs the package and leaves its version alone. A pinned entry holds it at that version.

## Commands

```
sill check              show what apply would do
sill apply              install, change, and remove packages to match the config
sill update             update packages that aren't pinned
sill import <provider>  pick installed packages and add them to the config
sill provider list      show which package tools are installed
sill provider install   install one of them
```

If a provider in the config isn't installed, `apply` installs it first.

### Removing packages

sill only removes packages it manages. A package becomes managed once it's in the config and `apply` has run, even if you installed it yourself earlier. The list lives in `%LOCALAPPDATA%\windowsill\state.json`.

Delete a line from the config and the next `apply` uninstalls that package. Packages that were never in the config are left alone.

This is a deliberate choice. A stricter sill would remove everything that isn't in the config, but on Windows that list includes drivers, vendor tools, runtimes that other apps pulled in, and whatever winget sees from the Store. Getting all of that into the config before the first `apply` isn't realistic, and one mistake would uninstall something you need. Tracking only what you've handed over to sill means a missing line can never cost you an app.

## Building

sill only runs on Windows, but you can build it from Linux or WSL. The Nix flake provides the Rust toolchain and the MinGW linker:

```
nix develop
cargo build --release
```

The binary ends up in `target/x86_64-pc-windows-gnu/release/sill.exe`.

`sandbox/copy.sh` builds it and sets up a Windows Sandbox config, so you can test on a clean machine.

## Future

Things I might add later:

- Symlink dotfiles and config folders into place
- More providers: PowerShell install scripts (`irm <url> | iex`), npm, uv, pip, Chocolatey
- Registry edits, for settings that have no UI or that reset after updates
- Optional Windows features, such as WSL, Hyper-V, ...
- User environment variables

#!/usr/bin/env bash
# Build sill and copy it to %TEMP%\sill-sandbox, with a sill.wsb that maps that folder
# into Windows Sandbox. Also put a copy of sill.wsb on the Windows desktop.
set -euo pipefail

cd "$(dirname "$0")/.."

# cmd.exe prints a warning when it starts in a WSL folder, so start it in C:\.
win() { (cd /mnt/c && cmd.exe /c "$1" 2>/dev/null | tr -d '\r'); }

host_folder="$(win 'echo %TEMP%')\\sill-sandbox"
dest=$(wslpath -u "$host_folder")
desktop=$(wslpath -u "$(win 'echo %USERPROFILE%')\\Desktop")

cargo build --release
mkdir -p "$dest"
cp target/x86_64-pc-windows-gnu/release/sill.exe "$dest/"
sed "s|@HOST_FOLDER@|${host_folder//\\/\\\\}|" sandbox/sill.wsb.template > "$dest/sill.wsb"
cp "$dest/sill.wsb" "$desktop/sill.wsb"

echo "Copied sill.exe to $host_folder"
echo "Start the sandbox with sill.wsb on the desktop"

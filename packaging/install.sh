#!/bin/sh
# Installs Tabard for the current user, with its icon and file type. Nothing needs root.
set -eu
cd "$(dirname "$0")"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 tabard            "$HOME/.local/bin/tabard"
install -Dm755 tabard-cli        "$HOME/.local/bin/tabard-cli"
install -Dm644 icon-256.png      "$data/icons/hicolor/256x256/apps/tabard.png"
install -Dm644 icon-48.png       "$data/icons/hicolor/48x48/apps/tabard.png"
install -Dm644 tabard-mime.xml   "$data/mime/packages/tabard.xml"
mkdir -p "$data/applications"
sed "s|^Exec=tabard|Exec=\"$HOME/.local/bin/tabard\"|" tabard.desktop > "$data/applications/tabard.desktop"
update-mime-database "$data/mime" 2>/dev/null || true
update-desktop-database "$data/applications" 2>/dev/null || true
echo "Tabard is installed. Find it in your applications menu, or run: $HOME/.local/bin/tabard"

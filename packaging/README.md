# Packaging

The icon is a Tabard design. After changing `icon.tabard` (or `icon-small.tabard`, used up to
32 pixels), redraw the pictures:

    cargo run -q -p tabard-cli -- icons packaging/icon.tabard packaging/icon-small.tabard packaging

`icon-256.png` is also built into the app as its window icon.

On Linux, `install.sh` installs the app for the current user with its icon and file type. It expects
the two programs next to it, so put it with them and the other files of this folder:

    mkdir -p dist/tabard && cp target/release/tabard target/release/tabard-cli packaging/* dist/tabard
    dist/tabard/install.sh

Windows takes `icon.ico`, macOS `icon.icns`.

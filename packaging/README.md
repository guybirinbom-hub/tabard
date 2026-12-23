# Packaging

The icon is a Tabard design. After changing `icon.tabard` (or `icon-small.tabard`, used up to
32 pixels), redraw the pictures:

    cargo run -q -p tabard-cli -- icons packaging/icon.tabard packaging/icon-small.tabard packaging

`icon-256.png` is also built into the app as its window icon.

On Linux, `install.sh` installs the app for the current user with its icon and file type. It expects
the two programs next to it, so put it with them and the other files of this folder:

    mkdir -p dist/tabard && cp target/release/tabard target/release/tabard-cli packaging/* dist/tabard
    dist/tabard/install.sh

On Windows an installer does that, without asking for an administrator. Build the programs with
`cargo build --release -p tabard-app -p tabard-cli --target x86_64-pc-windows-gnu` (or on Windows
itself), and give the folder they are in to [NSIS](https://nsis.sourceforge.io):

    makensis -DFROM=$PWD/target/x86_64-pc-windows-gnu/release -DOUT=$PWD/dist/Tabard-Setup.exe -DVERSION=0.1.0 packaging/windows/tabard.nsi

GitHub does this by itself: when the version in `Cargo.toml` is raised and pushed to `main`,
`.github/workflows/release.yml` builds the installer and makes it the latest release.

A newer installer replaces the program and leaves designs and settings alone.

`icon.icns` is for macOS.

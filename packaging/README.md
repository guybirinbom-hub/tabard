# Packaging

The icon is a Tabard design. After changing `icon.tabard` (or `icon-small.tabard`, used up to
32 pixels), redraw the pictures:

    cargo run -q -p tabard-cli -- icons packaging/icon.tabard packaging/icon-small.tabard packaging

`icon-256.png` is also built into the app as its window icon.

On Linux, install per user:

    install -Dm755 target/release/tabard      ~/.local/bin/tabard
    install -Dm644 packaging/tabard.desktop   ~/.local/share/applications/tabard.desktop
    install -Dm644 packaging/icon-256.png     ~/.local/share/icons/hicolor/256x256/apps/tabard.png
    install -Dm644 packaging/icon-48.png      ~/.local/share/icons/hicolor/48x48/apps/tabard.png
    install -Dm644 packaging/tabard-mime.xml  ~/.local/share/mime/packages/tabard.xml
    update-mime-database ~/.local/share/mime

Windows takes `icon.ico`, macOS `icon.icns`.

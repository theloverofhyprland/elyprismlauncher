# ElyPrismLauncher Rust Rewrite

This directory is the first Rust rewrite track for ElyPrismLauncher. It does not replace the existing C++/Qt launcher yet. It starts with a fast native shell that can read existing PrismLauncher data without migrating it.

## Goals

- Keep full PrismLauncher data compatibility: `instances/`, `instance.cfg`, `accounts.json`, launcher settings and modpack metadata.
- Match the PrismLauncher desktop layout closely enough that users do not need to relearn the app.
- Make cold startup feel instant by showing the main window first and moving network/index work to background tasks.
- Keep the existing C++ launcher usable while Rust modules replace features one by one.

## GUI choice

The prototype uses Slint because it is native, Rust-first, declarative, and suitable for recreating the Prism-style toolbar/list layout without embedding a browser. The alternative `iced` is also viable, but it is more experimental for a large Qt-like launcher UI and would require more custom widgets.

## Fast startup rules

1. Read only local files on startup.
2. Do not refresh accounts before the first window appears.
3. Do not hit metadata, modpack, news or update endpoints before the UI is visible.
4. Render cached instance data immediately.
5. Lazy-load icons and screenshots.
6. Move Java scanning, account refresh, news, metadata indexing and update checks to background jobs.

## Run locally

```powershell
clear-host
cd rust-launcher
cargo run -- --dir C:\Users\liden\AppData\Roaming\PrismLauncher
```

Or point it at a portable launcher data folder:

```powershell
clear-host
$env:ELYPRISM_ROOT="C:\Path\To\PrismLauncherData"
cd rust-launcher
cargo run
```

## Current prototype

Implemented:

- Slint desktop shell with Prism-like toolbar, left groups column and instance list.
- Detection of a Prism/ElyPrism data root through `--dir`, `ELYPRISM_ROOT`, current directory, executable directory or platform data directories.
- Read-only loading of `prismlauncher.cfg` / `elyprismlauncher.cfg`.
- Read-only loading of `accounts.json` formatVersion 3.
- Read-only scanning of `InstanceDir`, `AdditionalInstanceDirs` and per-instance `instance.cfg`.

Not implemented yet:

- Microsoft/Ely.by login and token refresh.
- Minecraft launch process.
- Instance editing.
- Mod metadata and modpack install/import/export.
- Theme/icon compatibility.
- Writing settings back to disk.

# ElyPrismLauncher Rust Rewrite

This directory is the incremental Rust rewrite track for ElyPrismLauncher. It does not replace the existing C++/Qt launcher yet. It starts with a fast native shell that reads existing PrismLauncher data without migrating it.

## Goals

- Keep full PrismLauncher data compatibility: `instances/`, `instance.cfg`, `accounts.json`, launcher settings and modpack metadata.
- Match the PrismLauncher desktop layout closely enough that users do not need to relearn the app.
- Make cold startup feel instant by showing the main window first and moving network/index work to background tasks.
- Keep the existing C++ launcher usable while Rust modules replace features one by one.

## Ely.by authentication

Click the account button in the top toolbar and enter an Ely.by username/email and password. Authentication uses Ely.by's Yggdrasil-compatible endpoint over HTTPS. The request runs on a worker thread, so the interface remains responsive.

The password is held only for the duration of the request and is never written to disk. The access token, client token and selected profile are saved to `elyby-accounts.json` in the launcher data directory. Ely.by sessions are kept separate from PrismLauncher's `accounts.json`, so existing Prism accounts and settings are not rewritten or damaged. On Unix, the session file is created with mode `0600`.

The module also implements Ely.by token validation and refresh for the later Minecraft launch stage. No authentication or refresh request runs during application startup.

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

## Tests

```powershell
clear-host
cd rust-launcher
cargo fmt --check
cargo test
```

## Current prototype

Implemented:

- Slint desktop shell with Prism-like toolbar, left groups column and instance list.
- Detection of a Prism/ElyPrism data root through `--dir`, `ELYPRISM_ROOT`, current directory, executable directory or platform data directories.
- Read-only loading of `prismlauncher.cfg` / `elyprismlauncher.cfg`.
- Read-only loading of `accounts.json` formatVersion 3.
- Read-only scanning of `InstanceDir`, `AdditionalInstanceDirs` and per-instance `instance.cfg`.
- Ely.by sign-in with background networking, error reporting and session persistence.
- Ely.by session validation and refresh primitives.

Not implemented yet:

- Passing an Ely.by session and authlib injector arguments to Minecraft.
- Microsoft login.
- Minecraft launch process.
- Instance editing.
- Mod metadata and modpack install/import/export.
- Theme/icon compatibility.
- Writing launcher settings back to disk.

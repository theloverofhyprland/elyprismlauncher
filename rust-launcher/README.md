# ElyPrismLauncher Rust Rewrite

This directory is the incremental Rust rewrite track for ElyPrismLauncher. It does not replace the existing C++/Qt launcher yet. It starts with a fast native shell that reads existing PrismLauncher data without migrating it.

## Goals

- Keep full PrismLauncher data compatibility: `instances/`, `instance.cfg`, `mmc-pack.json`, `accounts.json`, launcher settings and modpack metadata.
- Match the PrismLauncher desktop layout closely enough that users do not need to relearn the app.
- Make cold startup feel instant by showing the main window first and moving network/index work to background tasks.
- Keep the existing C++ launcher usable while Rust modules replace features one by one.

## Ely.by authentication

Click the account button in the top toolbar and enter an Ely.by username/email and password. If the account has two-factor authentication enabled, also enter the 6-digit code from your authenticator app; it is sent to Ely.by as `password:code`, as the Ely.by protocol requires.

The request runs on a worker thread, so the interface remains responsive. The password and code are held only for the duration of the request, are wiped from memory afterwards (`zeroize`) and are never written to disk.

The access token, client token and selected profile are saved to `elyby-accounts.json` in the launcher data directory, separately from PrismLauncher's `accounts.json`, so existing Prism accounts are never rewritten. The file is written atomically (temp file, fsync, rename). On Unix it is created with mode `0600` from the start; on Windows it inherits the ACL of your user profile folder and is stored unencrypted, so treat it like a password. If the file is ever corrupt, it is preserved as `elyby-accounts.json.bak` before a new one is written.

Token validation and refresh are implemented for the upcoming Minecraft launch stage. No authentication or refresh request runs during application startup.

## Fast startup rules

1. Read only local files on startup.
2. Do not refresh accounts before the first window appears.
3. Do not hit metadata, modpack, news or update endpoints before the UI is visible.
4. Render cached instance data immediately.
5. Lazy-load icons and screenshots.
6. Move Java scanning, account refresh, news, metadata indexing and update checks to background jobs.

## Run locally

Requires Rust 1.88 or newer.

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

## Checks

The same checks run in CI (`.github/workflows/rust-launcher.yml`) on Windows and Linux.

```powershell
clear-host
cd rust-launcher
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Current prototype

Implemented:

- Slint desktop shell with Prism-like toolbar, left groups column and instance list.
- Detection of a Prism/ElyPrism data root through `--dir`, `ELYPRISM_ROOT`, current directory, executable directory, platform data directories and the Linux Flatpak folder.
- Read-only loading of `prismlauncher.cfg` / `elyprismlauncher.cfg`.
- Read-only loading of `accounts.json` formatVersion 3.
- Read-only scanning of `InstanceDir`, `AdditionalInstanceDirs`, per-instance `instance.cfg` and the Minecraft version from `mmc-pack.json`.
- Ely.by sign-in with two-factor support, background networking, error reporting and session persistence.
- Ely.by session validation and refresh primitives.

Not implemented yet:

- Passing an Ely.by session and authlib-injector arguments to Minecraft.
- Microsoft login.
- Minecraft launch process.
- Instance editing.
- Mod metadata and modpack install/import/export.
- Theme/icon compatibility.
- Writing launcher settings back to disk.

# ElyPrismLauncher Rust Rewrite

This directory is the incremental Rust rewrite track for ElyPrismLauncher. It does not replace the existing C++/Qt launcher yet. It starts with a fast native shell that reads existing PrismLauncher data without migrating it.

## Goals

- Keep full PrismLauncher data compatibility: `instances/`, `instance.cfg`, `mmc-pack.json`, `accounts.json`, launcher settings and modpack metadata.
- Match the PrismLauncher desktop layout closely enough that users do not need to relearn the app.
- Make cold startup feel instant by showing the main window first and moving network/index work to background tasks.
- Keep the existing C++ launcher usable while Rust modules replace features one by one.

## Ely.by authentication and token storage

Click the account button in the top toolbar and enter an Ely.by username/email and password. If the account has two-factor authentication enabled, also enter the 6-digit code from your authenticator app; it is sent to Ely.by as `password:code`, as the Ely.by protocol requires.

The request runs on a worker thread, so the interface remains responsive. The password and code are held only for the duration of the request, are wiped from memory afterwards (`zeroize`) and are never written to disk.

Session metadata is saved to `elyby-accounts.json` in the launcher data directory, separately from PrismLauncher's `accounts.json`, so existing Prism accounts are never rewritten. Access tokens are not written to that JSON. They are stored in the platform keychain where available:

- Windows: Credential Manager
- macOS: Keychain
- Linux: Secret Service through the desktop keyring

If the platform keychain is unavailable (common in portable or minimal Linux sessions), the launcher falls back to an owner-only token file under `elyby-secrets/`. This keeps portable installs usable, but it is not encrypted at rest. If `elyby-accounts.json` is ever corrupt, it is preserved as `elyby-accounts.json.bak` before a new one is written.

Token validation and refresh are implemented for launch and future background refresh work. No authentication or refresh request runs during application startup.

## Launch support

The `Launch` button now starts Minecraft with the active Ely.by session:

- reads the selected instance `mmc-pack.json`;
- reads component metadata from Prism's `meta/` cache and instance `patches/`;
- builds the Java classpath from existing local libraries;
- extracts native libraries into the instance `natives/` directory;
- adds `authlib-injector` as a Java agent for `https://authserver.ely.by/api/authlib-injector`;
- substitutes Mojang/Prism launch variables, including Ely.by player name, UUID and access token;
- starts Java on a worker thread so the UI stays responsive.

The launcher intentionally does not download missing Minecraft libraries or assets yet. Use PrismLauncher once for the instance first, or keep the Prism metadata/libraries cache intact. `authlib-injector.jar` is cached under `elyprismlauncher/authlib-injector/`; if the automatic GitHub download fails, place the jar there manually.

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
- Keychain-backed Ely.by access-token storage with a documented portable fallback.
- Ely.by session validation and refresh primitives.
- First-pass Minecraft launching for instances whose libraries/assets/meta are already present.

Not implemented yet:

- Downloading missing Minecraft libraries/assets.
- Microsoft login.
- Instance editing.
- Mod metadata and modpack install/import/export.
- Theme/icon compatibility.
- Writing launcher settings back to disk.

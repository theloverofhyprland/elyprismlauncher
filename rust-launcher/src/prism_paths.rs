use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn detect_launcher_root() -> Result<PathBuf> {
    if let Some(path) = arg_value("--dir") {
        return Ok(PathBuf::from(path));
    }

    if let Ok(path) = std::env::var("ELYPRISM_ROOT") {
        return Ok(PathBuf::from(path));
    }

    let cwd = std::env::current_dir().context("failed to read current directory")?;
    if looks_like_prism_root(&cwd) {
        return Ok(cwd);
    }

    if let Some(path) = portable_root_from_exe()? {
        if looks_like_prism_root(&path) {
            return Ok(path);
        }
    }

    platform_default_root().context("could not find a Prism/ElyPrism data folder")
}

fn arg_value(name: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == name {
            return args.next();
        }
        if let Some(value) = arg.strip_prefix(&format!("{}=", name)) {
            return Some(value.to_string());
        }
    }
    None
}

fn portable_root_from_exe() -> Result<Option<PathBuf>> {
    let exe = std::env::current_exe().context("failed to read executable path")?;
    Ok(exe.parent().map(Path::to_path_buf))
}

fn looks_like_prism_root(path: &Path) -> bool {
    path.join("prismlauncher.cfg").exists()
        || path.join("elyprismlauncher.cfg").exists()
        || path.join("instances").is_dir()
        || path.join("accounts.json").exists()
}

fn platform_default_root() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let roaming = dirs::data_dir()?;
        let candidates = [
            roaming.join("PrismLauncher"),
            roaming.join("prismlauncher"),
            roaming.join("ElyPrismLauncher"),
        ];
        return candidates.into_iter().find(|path| looks_like_prism_root(path));
    }

    #[cfg(target_os = "macos")]
    {
        let data = dirs::data_dir()?;
        let candidates = [
            data.join("PrismLauncher"),
            data.join("prismlauncher"),
            data.join("ElyPrismLauncher"),
        ];
        return candidates.into_iter().find(|path| looks_like_prism_root(path));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let data = dirs::data_dir()?;
        let candidates = [
            data.join("PrismLauncher"),
            data.join("prismlauncher"),
            data.join("ElyPrismLauncher"),
        ];
        return candidates.into_iter().find(|path| looks_like_prism_root(path));
    }

    #[allow(unreachable_code)]
    None
}

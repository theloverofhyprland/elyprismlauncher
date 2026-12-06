use anyhow::{Context, Result, bail};
use reqwest::blocking::Client;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

const AUTHLIB_INJECTOR_API: &str = "https://authserver.ely.by/api/authlib-injector";
const AUTHLIB_DOWNLOAD_URL: &str = "https://github.com/yushijinhun/authlib-injector/releases/latest/download/authlib-injector.jar";
const AUTHLIB_FILE: &str = "authlib-injector.jar";

pub fn jvm_arguments(root: &Path) -> Result<Vec<String>> {
    let jar = ensure_authlib_injector(root)?;
    Ok(vec![format!(
        "-javaagent:{}={AUTHLIB_INJECTOR_API}",
        jar.display()
    )])
}

fn ensure_authlib_injector(root: &Path) -> Result<PathBuf> {
    let dir = root.join("elyprismlauncher").join("authlib-injector");
    let jar = dir.join(AUTHLIB_FILE);
    if jar.exists() && fs::metadata(&jar)?.len() > 0 {
        return Ok(jar);
    }

    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .user_agent(concat!("ElyPrismLauncher/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .build()?;

    // Warm the Ely.by metadata endpoint first. This catches captive portals and
    // bad TLS before the user waits for Java to start.
    let preflight = client
        .get(AUTHLIB_INJECTOR_API)
        .send()
        .context("could not contact Ely.by authlib-injector endpoint")?;
    if !preflight.status().is_success() {
        bail!("Ely.by authlib-injector endpoint returned {}", preflight.status());
    }

    let response = client
        .get(AUTHLIB_DOWNLOAD_URL)
        .send()
        .context("could not download authlib-injector")?;
    if !response.status().is_success() {
        bail!(
            "authlib-injector download returned {}; place authlib-injector.jar in {} manually",
            response.status(),
            dir.display()
        );
    }

    let temp = jar.with_extension("jar.tmp");
    let mut file = fs::File::create(&temp).with_context(|| format!("failed to create {}", temp.display()))?;
    let bytes = response.bytes().context("failed to read authlib-injector download")?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    fs::rename(&temp, &jar).with_context(|| format!("failed to commit {}", jar.display()))?;
    Ok(jar)
}

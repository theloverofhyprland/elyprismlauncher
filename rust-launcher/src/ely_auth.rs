use anyhow::{Context, Result, bail};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use uuid::Uuid;

const AUTHENTICATE_URL: &str = "https://authserver.ely.by/auth/authenticate";
const VALIDATE_URL: &str = "https://authserver.ely.by/auth/validate";
const REFRESH_URL: &str = "https://authserver.ely.by/auth/refresh";
const SESSION_FILE: &str = "elyby-accounts.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ElyProfile {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElySession {
    #[serde(rename = "accessToken")]
    pub access_token: String,
    #[serde(rename = "clientToken")]
    pub client_token: String,
    #[serde(rename = "selectedProfile")]
    pub selected_profile: ElyProfile,
}

#[derive(Debug, Serialize)]
struct AuthenticateRequest<'a> {
    username: &'a str,
    password: &'a str,
    #[serde(rename = "clientToken")]
    client_token: &'a str,
    #[serde(rename = "requestUser")]
    request_user: bool,
}

#[derive(Debug, Serialize)]
struct TokenRequest<'a> {
    #[serde(rename = "accessToken")]
    access_token: &'a str,
    #[serde(rename = "clientToken")]
    client_token: &'a str,
    #[serde(rename = "selectedProfile", skip_serializing_if = "Option::is_none")]
    selected_profile: Option<&'a ElyProfile>,
    #[serde(rename = "requestUser", skip_serializing_if = "Option::is_none")]
    request_user: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct ElyError {
    #[serde(default, rename = "errorMessage")]
    error_message: String,
    #[serde(default)]
    error: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct SessionStore {
    #[serde(default)]
    active_profile_id: String,
    #[serde(default)]
    accounts: Vec<ElySession>,
}

pub fn authenticate(root: &Path, username: &str, password: &str) -> Result<ElySession> {
    let username = username.trim();
    if username.is_empty() || password.is_empty() {
        bail!("Enter your Ely.by username/email and password");
    }

    let client_token = load_client_token(root).unwrap_or_else(|| Uuid::new_v4().to_string());
    let client = http_client()?;
    let response = client
        .post(AUTHENTICATE_URL)
        .json(&AuthenticateRequest {
            username,
            password,
            client_token: &client_token,
            request_user: true,
        })
        .send()
        .context("could not contact Ely.by")?;

    let session = decode_json_response(response, "Ely.by sign-in failed")?;
    save_session(root, &session)?;
    Ok(session)
}

pub fn validate(session: &ElySession) -> Result<bool> {
    let response = http_client()?
        .post(VALIDATE_URL)
        .json(&TokenRequest {
            access_token: &session.access_token,
            client_token: &session.client_token,
            selected_profile: None,
            request_user: None,
        })
        .send()
        .context("could not contact Ely.by")?;
    Ok(response.status().is_success())
}

pub fn refresh(root: &Path, session: &ElySession) -> Result<ElySession> {
    let response = http_client()?
        .post(REFRESH_URL)
        .json(&TokenRequest {
            access_token: &session.access_token,
            client_token: &session.client_token,
            selected_profile: Some(&session.selected_profile),
            request_user: Some(true),
        })
        .send()
        .context("could not contact Ely.by")?;
    let refreshed = decode_json_response(response, "Ely.by session refresh failed")?;
    save_session(root, &refreshed)?;
    Ok(refreshed)
}

pub fn load_sessions(root: &Path) -> Result<Vec<ElySession>> {
    let path = session_path(root);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
    let store: SessionStore = serde_json::from_slice(&bytes)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    Ok(store.accounts)
}

fn save_session(root: &Path, session: &ElySession) -> Result<()> {
    let path = session_path(root);
    let mut store = if path.exists() {
        let bytes = fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
        serde_json::from_slice(&bytes).unwrap_or_default()
    } else {
        SessionStore::default()
    };

    store.active_profile_id = session.selected_profile.id.clone();
    if let Some(existing) = store
        .accounts
        .iter_mut()
        .find(|item| item.selected_profile.id == session.selected_profile.id)
    {
        *existing = session.clone();
    } else {
        store.accounts.push(session.clone());
    }

    fs::create_dir_all(root).with_context(|| format!("failed to create {}", root.display()))?;
    let temp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(&store)?;
    fs::write(&temp, bytes).with_context(|| format!("failed to write {}", temp.display()))?;
    restrict_permissions(&temp)?;
    if path.exists() {
        fs::remove_file(&path).with_context(|| format!("failed to replace {}", path.display()))?;
    }
    fs::rename(&temp, &path).with_context(|| format!("failed to commit {}", path.display()))?;
    restrict_permissions(&path)?;
    Ok(())
}

fn load_client_token(root: &Path) -> Option<String> {
    load_sessions(root)
        .ok()?
        .into_iter()
        .next()
        .map(|session| session.client_token)
}

fn session_path(root: &Path) -> PathBuf {
    root.join(SESSION_FILE)
}

fn http_client() -> Result<Client> {
    Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("ElyPrismLauncher/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .build()
        .context("failed to initialise HTTPS client")
}

fn decode_json_response<T: for<'de> Deserialize<'de>>(
    response: reqwest::blocking::Response,
    fallback: &str,
) -> Result<T> {
    let status = response.status();
    let bytes = response.bytes().context("failed to read Ely.by response")?;
    if !status.is_success() {
        let error: ElyError = serde_json::from_slice(&bytes).unwrap_or(ElyError {
            error_message: String::new(),
            error: String::new(),
        });
        let message = if !error.error_message.is_empty() {
            error.error_message
        } else if !error.error.is_empty() {
            error.error
        } else {
            format!("{fallback} ({status})")
        };
        bail!(message);
    }
    serde_json::from_slice(&bytes).context("Ely.by returned an invalid response")
}

#[cfg(unix)]
fn restrict_permissions(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .with_context(|| format!("failed to protect {}", path.display()))
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_authenticate_response() {
        let response = br#"{
            "accessToken":"secret",
            "clientToken":"client",
            "selectedProfile":{"id":"0123456789abcdef","name":"Player"}
        }"#;
        let session: ElySession = serde_json::from_slice(response).unwrap();
        assert_eq!(session.selected_profile.name, "Player");
        assert_eq!(session.client_token, "client");
    }

    #[test]
    fn replaces_existing_profile_without_storing_password() {
        let root = std::env::temp_dir().join(format!("elyprism-auth-test-{}", Uuid::new_v4()));
        let first = ElySession {
            access_token: "one".into(),
            client_token: "client".into(),
            selected_profile: ElyProfile { id: "id".into(), name: "Player".into() },
        };
        let mut second = first.clone();
        second.access_token = "two".into();
        save_session(&root, &first).unwrap();
        save_session(&root, &second).unwrap();
        let saved = fs::read_to_string(session_path(&root)).unwrap();
        assert!(!saved.contains("password"));
        let sessions = load_sessions(&root).unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].access_token, "two");
        fs::remove_dir_all(root).unwrap();
    }
}

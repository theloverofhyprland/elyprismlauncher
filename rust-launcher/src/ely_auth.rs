use anyhow::{Context, Result, bail};
use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use uuid::Uuid;

const AUTHENTICATE_URL: &str = "https://authserver.ely.by/auth/authenticate";
const VALIDATE_URL: &str = "https://authserver.ely.by/auth/validate";
const REFRESH_URL: &str = "https://authserver.ely.by/auth/refresh";
const SESSION_FILE: &str = "elyby-accounts.json";

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ElyProfile {
    pub id: String,
    pub name: String,
}

impl fmt::Debug for ElyProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ElyProfile")
            .field("id", &self.id)
            .field("name", &self.name)
            .finish()
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ElySession {
    #[serde(rename = "accessToken")]
    pub access_token: String,
    #[serde(rename = "clientToken")]
    pub client_token: String,
    #[serde(rename = "selectedProfile")]
    pub selected_profile: ElyProfile,
}

// Manual Debug: never print accessToken/clientToken, they are bearer secrets.
impl fmt::Debug for ElySession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ElySession")
            .field("access_token", &"[redacted]")
            .field("client_token", &"[redacted]")
            .field("selected_profile", &self.selected_profile)
            .finish()
    }
}

#[derive(Serialize)]
struct AuthenticateRequest<'a> {
    username: &'a str,
    password: &'a str,
    #[serde(rename = "clientToken")]
    client_token: &'a str,
    #[serde(rename = "requestUser")]
    request_user: bool,
}

// Manual Debug: never print username/password even in error-path logging.
impl fmt::Debug for AuthenticateRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthenticateRequest")
            .field("username", &"[redacted]")
            .field("password", &"[redacted]")
            .field("client_token", &"[redacted]")
            .field("request_user", &self.request_user)
            .finish()
    }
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

impl fmt::Debug for TokenRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenRequest")
            .field("access_token", &"[redacted]")
            .field("client_token", &"[redacted]")
            .field("selected_profile", &self.selected_profile)
            .field("request_user", &self.request_user)
            .finish()
    }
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

/// Returns Ok(true/false) only when Ely.by actually answered the validity question
/// (200 = valid, 401/403 = invalid). Any other failure (network error, 5xx, bad
/// body) is returned as Err so callers do not mistake "server is down" for
/// "token is invalid" and discard a session that is still good.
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

    match response.status() {
        status if status.is_success() => Ok(true),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Ok(false),
        status => bail!("Ely.by token validation failed unexpectedly ({status})"),
    }
}

pub fn refresh(root: &Path, session: &ElySession) -> Result<ElySession> {
    // selectedProfile is only meaningful when switching between multiple profiles
    // on the same token; Ely.by accounts have exactly one profile, and some
    // Yggdrasil-compatible servers reject /auth/refresh when it is present.
    let response = http_client()?
        .post(REFRESH_URL)
        .json(&TokenRequest {
            access_token: &session.access_token,
            client_token: &session.client_token,
            selected_profile: None,
            request_user: Some(true),
        })
        .send()
        .context("could not contact Ely.by")?;
    let refreshed = decode_json_response(response, "Ely.by session refresh failed")?;
    save_session(root, &refreshed)?;
    Ok(refreshed)
}

pub fn load_sessions(root: &Path) -> Result<Vec<ElySession>> {
    Ok(load_store(root)?.accounts)
}

/// The session the launcher should use by default: the one that was most
/// recently signed in or refreshed, falling back to the first stored account.
pub fn load_active_session(root: &Path) -> Result<Option<ElySession>> {
    let store = load_store(root)?;
    let active = store
        .accounts
        .iter()
        .find(|account| account.selected_profile.id == store.active_profile_id)
        .or_else(|| store.accounts.first())
        .cloned();
    Ok(active)
}

fn load_store(root: &Path) -> Result<SessionStore> {
    let path = session_path(root);
    if !path.exists() {
        return Ok(SessionStore::default());
    }
    let bytes = fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_slice(&bytes).with_context(|| format!("failed to parse {}", path.display()))
}

fn save_session(root: &Path, session: &ElySession) -> Result<()> {
    let path = session_path(root);
    let mut store = if path.exists() {
        let bytes =
            fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
        match serde_json::from_slice(&bytes) {
            Ok(store) => store,
            Err(_) => {
                // Do not silently drop other saved accounts if the file is corrupt:
                // preserve the broken file next to it instead of overwriting it blind.
                let backup = path.with_extension("json.bak");
                let _ = fs::write(&backup, &bytes);
                SessionStore::default()
            }
        }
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
    write_restricted(&temp, &bytes)
        .with_context(|| format!("failed to write {}", temp.display()))?;
    // fs::rename replaces the destination atomically on both Unix (rename(2))
    // and Windows (MoveFileExW with MOVEFILE_REPLACE_EXISTING), so there is no
    // window where neither the old nor the new file exists.
    fs::rename(&temp, &path).with_context(|| format!("failed to commit {}", path.display()))?;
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

/// Creates `path` with owner-only permissions from the moment it exists, then
/// writes `bytes` and fsyncs. This avoids a window on Unix where a
/// world-readable temp file briefly holds a live access token.
#[cfg(unix)]
fn write_restricted(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(not(unix))]
fn write_restricted(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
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
    fn debug_output_never_contains_secrets() {
        let session = ElySession {
            access_token: "super-secret-token".into(),
            client_token: "super-secret-client".into(),
            selected_profile: ElyProfile {
                id: "id".into(),
                name: "Player".into(),
            },
        };
        let debug = format!("{session:?}");
        assert!(!debug.contains("super-secret-token"));
        assert!(!debug.contains("super-secret-client"));
    }

    #[test]
    fn replaces_existing_profile_without_storing_password() {
        let root = std::env::temp_dir().join(format!("elyprism-auth-test-{}", Uuid::new_v4()));
        let first = ElySession {
            access_token: "one".into(),
            client_token: "client".into(),
            selected_profile: ElyProfile {
                id: "id".into(),
                name: "Player".into(),
            },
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

    #[test]
    fn corrupt_store_is_backed_up_not_discarded_silently() {
        let root = std::env::temp_dir().join(format!("elyprism-auth-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        fs::write(session_path(&root), b"{ not json").unwrap();

        let session = ElySession {
            access_token: "one".into(),
            client_token: "client".into(),
            selected_profile: ElyProfile {
                id: "id".into(),
                name: "Player".into(),
            },
        };
        save_session(&root, &session).unwrap();

        assert!(session_path(&root).with_extension("json.bak").exists());
        let sessions = load_sessions(&root).unwrap();
        assert_eq!(sessions.len(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn active_session_prefers_active_profile_id() {
        let root = std::env::temp_dir().join(format!("elyprism-auth-test-{}", Uuid::new_v4()));
        let first = ElySession {
            access_token: "one".into(),
            client_token: "client".into(),
            selected_profile: ElyProfile {
                id: "first".into(),
                name: "First".into(),
            },
        };
        let second = ElySession {
            access_token: "two".into(),
            client_token: "client".into(),
            selected_profile: ElyProfile {
                id: "second".into(),
                name: "Second".into(),
            },
        };
        save_session(&root, &first).unwrap();
        save_session(&root, &second).unwrap();

        let active = load_active_session(&root).unwrap().unwrap();
        assert_eq!(active.selected_profile.id, "second");
        fs::remove_dir_all(root).unwrap();
    }
}

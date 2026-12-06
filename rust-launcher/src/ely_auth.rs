use crate::secret_store;
use anyhow::{Context, Result, bail};
use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use uuid::Uuid;
use zeroize::Zeroizing;

const AUTHENTICATE_URL: &str = "https://authserver.ely.by/auth/authenticate";
const VALIDATE_URL: &str = "https://authserver.ely.by/auth/validate";
const REFRESH_URL: &str = "https://authserver.ely.by/auth/refresh";
const SESSION_FILE: &str = "elyby-accounts.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ElyProfile {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ElySession {
    #[serde(rename = "accessToken", skip_serializing, default)]
    pub access_token: String,
    #[serde(rename = "clientToken")]
    pub client_token: String,
    #[serde(rename = "selectedProfile")]
    pub selected_profile: ElyProfile,
    #[serde(default, rename = "tokenStorage")]
    pub token_storage: String,
}

impl fmt::Debug for ElySession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ElySession")
            .field("access_token", &"[redacted]")
            .field("client_token", &"[redacted]")
            .field("selected_profile", &self.selected_profile)
            .field("token_storage", &self.token_storage)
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

impl fmt::Debug for AuthenticateRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthenticateRequest")
            .field("username", &self.username)
            .field("password", &"[redacted]")
            .field("client_token", &"[redacted]")
            .field("request_user", &self.request_user)
            .finish()
    }
}

#[derive(Serialize)]
struct TokenRequest<'a> {
    #[serde(rename = "accessToken")]
    access_token: &'a str,
    #[serde(rename = "clientToken")]
    client_token: &'a str,
    #[serde(rename = "requestUser", skip_serializing_if = "Option::is_none")]
    request_user: Option<bool>,
}

impl fmt::Debug for TokenRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenRequest")
            .field("access_token", &"[redacted]")
            .field("client_token", &"[redacted]")
            .field("request_user", &self.request_user)
            .finish()
    }
}

#[derive(Debug, Default, Deserialize)]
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

pub fn authenticate(root: &Path, username: &str, password: &str, totp: &str) -> Result<ElySession> {
    let username = username.trim();
    let totp = totp.trim();
    if username.is_empty() || password.is_empty() {
        bail!("Enter your Ely.by username/email and password");
    }
    if !totp.is_empty() && !totp.chars().all(|c| c.is_ascii_digit()) {
        bail!("The two-factor code must contain digits only");
    }

    let password = if totp.is_empty() {
        Zeroizing::new(password.to_owned())
    } else {
        Zeroizing::new(format!("{password}:{totp}"))
    };

    let client_token = load_client_token(root).unwrap_or_else(|| Uuid::new_v4().to_string());
    let response = http_client()?
        .post(AUTHENTICATE_URL)
        .json(&AuthenticateRequest {
            username,
            password: &password,
            client_token: &client_token,
            request_user: true,
        })
        .send()
        .context("could not contact Ely.by")?;

    let mut session: ElySession = decode_json_response(response, "Ely.by sign-in failed")?;
    session.token_storage = secret_store::store_access_token(
        root,
        &session.selected_profile.id,
        &session.access_token,
    )?;
    save_session(root, &session)?;
    Ok(session)
}

#[allow(dead_code)]
pub fn validate(session: &ElySession) -> Result<bool> {
    let response = http_client()?
        .post(VALIDATE_URL)
        .json(&TokenRequest {
            access_token: &session.access_token,
            client_token: &session.client_token,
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

#[allow(dead_code)]
pub fn refresh(root: &Path, session: &ElySession) -> Result<ElySession> {
    let response = http_client()?
        .post(REFRESH_URL)
        .json(&TokenRequest {
            access_token: &session.access_token,
            client_token: &session.client_token,
            request_user: Some(true),
        })
        .send()
        .context("could not contact Ely.by")?;
    let mut refreshed: ElySession =
        decode_json_response(response, "Ely.by session refresh failed")?;
    refreshed.token_storage = secret_store::store_access_token(
        root,
        &refreshed.selected_profile.id,
        &refreshed.access_token,
    )?;
    save_session(root, &refreshed)?;
    Ok(refreshed)
}

pub fn load_sessions(root: &Path) -> Result<Vec<ElySession>> {
    Ok(load_store(root)?.accounts)
}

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
    let mut store: SessionStore = serde_json::from_slice(&bytes)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    for account in &mut store.accounts {
        let legacy = if account.access_token.is_empty() {
            None
        } else {
            Some(account.access_token.as_str())
        };
        account.access_token =
            secret_store::load_access_token(root, &account.selected_profile.id, legacy)?;
        if account.token_storage.is_empty() {
            account.token_storage = "keyring-or-fallback".into();
        }
    }
    Ok(store)
}

fn save_session(root: &Path, session: &ElySession) -> Result<()> {
    let path = session_path(root);
    let mut store = if path.exists() {
        let bytes =
            fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
        match serde_json::from_slice(&bytes) {
            Ok(store) => store,
            Err(_) => {
                let backup = backup_path(root);
                write_restricted(&backup, &bytes).with_context(|| {
                    format!(
                        "{} is corrupt and could not be backed up to {}",
                        path.display(),
                        backup.display()
                    )
                })?;
                SessionStore::default()
            }
        }
    } else {
        SessionStore::default()
    };

    let mut persisted = session.clone();
    persisted.access_token.clear();
    store.active_profile_id = persisted.selected_profile.id.clone();
    if let Some(existing) = store
        .accounts
        .iter_mut()
        .find(|item| item.selected_profile.id == persisted.selected_profile.id)
    {
        *existing = persisted;
    } else {
        store.accounts.push(persisted);
    }

    fs::create_dir_all(root).with_context(|| format!("failed to create {}", root.display()))?;
    let temp = root.join(format!("{SESSION_FILE}.tmp"));
    let bytes = Zeroizing::new(serde_json::to_vec_pretty(&store)?);
    write_restricted(&temp, &bytes)
        .with_context(|| format!("failed to write {}", temp.display()))?;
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

fn backup_path(root: &Path) -> PathBuf {
    root.join(format!("{SESSION_FILE}.bak"))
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
        let error: ElyError = serde_json::from_slice(&bytes).unwrap_or_default();
        bail!(describe_error(&error, fallback, status));
    }
    serde_json::from_slice(&bytes).context("Ely.by returned an invalid response")
}

fn describe_error(error: &ElyError, fallback: &str, status: StatusCode) -> String {
    let lower = error.error_message.to_ascii_lowercase();
    if lower.contains("two factor") || lower.contains("two-factor") || lower.contains("totp") {
        return "This account uses two-factor authentication. Enter the code from your authenticator app and try again.".into();
    }
    if !error.error_message.is_empty() {
        error.error_message.clone()
    } else if !error.error.is_empty() {
        error.error.clone()
    } else {
        format!("{fallback} ({status})")
    }
}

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
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!("elyprism-auth-test-{}", Uuid::new_v4()))
    }

    fn session(id: &str, token: &str) -> ElySession {
        ElySession {
            access_token: token.into(),
            client_token: "client".into(),
            selected_profile: ElyProfile {
                id: id.into(),
                name: id.to_uppercase(),
            },
            token_storage: "test".into(),
        }
    }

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
    fn serialised_session_does_not_contain_access_token() {
        let json = serde_json::to_string(&session("id", "super-secret-token")).unwrap();
        assert!(!json.contains("super-secret-token"));
        assert!(!json.contains("accessToken"));
    }

    #[test]
    fn debug_output_never_contains_secrets() {
        let mut session = session("id", "super-secret-token");
        session.client_token = "super-secret-client".into();
        let debug = format!("{session:?}");
        assert!(!debug.contains("super-secret-token"));
        assert!(!debug.contains("super-secret-client"));

        let request = AuthenticateRequest {
            username: "user",
            password: "hunter2",
            client_token: "c",
            request_user: true,
        };
        assert!(!format!("{request:?}").contains("hunter2"));
    }

    #[test]
    fn refresh_request_omits_selected_profile() {
        let json = serde_json::to_string(&TokenRequest {
            access_token: "a",
            client_token: "c",
            request_user: Some(true),
        })
        .unwrap();
        assert!(!json.contains("selectedProfile"));
    }

    #[test]
    fn two_factor_error_gets_a_clear_message() {
        let error = ElyError {
            error: "ForbiddenOperationException".into(),
            error_message: "Account protected with two factor auth.".into(),
        };
        let message = describe_error(&error, "fallback", StatusCode::UNAUTHORIZED);
        assert!(message.contains("two-factor"));
    }

    #[test]
    fn corrupt_store_is_backed_up_not_discarded_silently() {
        let root = temp_root();
        fs::create_dir_all(&root).unwrap();
        fs::write(session_path(&root), b"{ not json").unwrap();
        let mut stored = session("id", "");
        stored.token_storage = "test".into();
        save_session(&root, &stored).unwrap();
        assert_eq!(fs::read(backup_path(&root)).unwrap(), b"{ not json");
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn session_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let root = temp_root();
        save_session(&root, &session("id", "one")).unwrap();
        let mode = fs::metadata(session_path(&root))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        fs::remove_dir_all(root).unwrap();
    }
}

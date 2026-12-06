#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use slint::{Image, ModelRc, VecModel};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;

mod authlib;
mod ely_auth;
mod launch;
mod prism_data;
mod prism_paths;
mod secret_store;

slint::include_modules!();

fn main() -> Result<()> {
    let startup = std::time::Instant::now();
    let root = prism_paths::detect_launcher_root()?;
    let state = prism_data::load_fast(&root)?;
    let ely_accounts = ely_auth::load_sessions(&root).unwrap_or_default();
    let active_ely_account = ely_auth::load_active_session(&root).unwrap_or_default();
    let active_session = Arc::new(Mutex::new(active_ely_account.clone()));

    let ui = AppWindow::new()?;
    ui.set_launcher_root(root.display().to_string().into());
    ui.set_groups(build_groups(&root, &state.instances));
    ui.set_selected_index(if state.instances.is_empty() { -1 } else { 0 });
    ui.set_account_text(
        active_ely_account
            .map(|account| account.selected_profile.name)
            .unwrap_or_else(|| "Accounts".into())
            .into(),
    );
    ui.set_status_text(
        format!(
            "{} instances, {} accounts loaded in {} ms",
            state.instances.len(),
            state.accounts.len() + ely_accounts.len(),
            startup.elapsed().as_millis()
        )
        .into(),
    );

    let state = Rc::new(state);
    {
        let state = Rc::clone(&state);
        let weak = ui.as_weak();
        ui.on_instance_selected(move |index| {
            let Some(instance) = state.instances.get(index as usize) else {
                return;
            };
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let version = instance
                .minecraft_version
                .clone()
                .unwrap_or_else(|| "unknown version".into());
            ui.set_status_text(format!("{} — Minecraft {}", instance.name, version).into());
        });
    }

    {
        let state = Rc::clone(&state);
        let root = root.clone();
        let active_session = Arc::clone(&active_session);
        let weak = ui.as_weak();
        ui.on_launch_requested(move |index| {
            let Some(instance) = state.instances.get(index as usize).cloned() else {
                return;
            };
            let session = active_session.lock().ok().and_then(|guard| guard.clone());
            let Some(session) = session else {
                if let Some(ui) = weak.upgrade() {
                    ui.set_status_text("Sign in with Ely.by before launching".into());
                    ui.set_login_visible(true);
                }
                return;
            };

            if let Some(ui) = weak.upgrade() {
                ui.set_status_text(format!("Starting {}…", instance.name).into());
            }

            let request = launch::LaunchRequest {
                root: root.clone(),
                instance,
                session,
            };
            let weak = weak.clone();
            std::thread::spawn(move || {
                let result = launch::launch(request);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        match result {
                            Ok(pid) => {
                                ui.set_status_text(format!("Minecraft started (pid {pid})").into())
                            }
                            Err(error) => {
                                ui.set_status_text(format!("Launch failed: {error:#}").into())
                            }
                        }
                    }
                });
            });
        });
    }

    {
        let state = Rc::clone(&state);
        ui.on_open_folder_requested(move |index| {
            if let Some(instance) = state.instances.get(index as usize) {
                open_folder(&instance.path);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_action_requested(move |action| {
            if let Some(ui) = weak.upgrade() {
                ui.set_status_text(format!("{action} is not implemented yet").into());
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_accounts_requested(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_login_error("".into());
                ui.set_login_visible(true);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_close_login_requested(move || {
            if let Some(ui) = weak.upgrade()
                && !ui.get_login_busy()
            {
                ui.set_login_visible(false);
                ui.set_login_password("".into());
                ui.set_login_totp("".into());
            }
        });
    }

    {
        let root = root.clone();
        let active_session = Arc::clone(&active_session);
        let weak = ui.as_weak();
        ui.on_ely_login_requested(move |username, password, totp| {
            let username = username.to_string();
            let password = Zeroizing::new(password.to_string());
            let totp = Zeroizing::new(totp.to_string());
            if let Some(ui) = weak.upgrade() {
                ui.set_login_busy(true);
                ui.set_login_error("".into());
                ui.set_status_text("Signing in to Ely.by…".into());
            }

            let root = root.clone();
            let weak = weak.clone();
            let active_session = Arc::clone(&active_session);
            std::thread::spawn(move || {
                let result = ely_auth::authenticate(&root, &username, &password, &totp);
                if let Ok(session) = &result
                    && let Ok(mut slot) = active_session.lock()
                {
                    *slot = Some(session.clone());
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_login_busy(false);
                        ui.set_login_password("".into());
                        ui.set_login_totp("".into());
                        match result {
                            Ok(session) => {
                                let player = session.selected_profile.name;
                                ui.set_account_text(player.clone().into());
                                ui.set_status_text(format!("Signed in as {player}").into());
                                ui.set_login_visible(false);
                            }
                            Err(error) => {
                                ui.set_login_error(format!("{error:#}").into());
                                ui.set_status_text("Ely.by sign-in failed".into());
                            }
                        }
                    }
                });
            });
        });
    }

    ui.run()?;
    Ok(())
}

/// Groups instances the way Prism's instance view does: ungrouped instances
/// first, then every named group in alphabetical order.
fn build_groups(root: &Path, instances: &[prism_data::Instance]) -> ModelRc<InstanceGroup> {
    let mut grouped: BTreeMap<String, Vec<InstanceItem>> = BTreeMap::new();

    for (index, instance) in instances.iter().enumerate() {
        let group = instance.group.clone().unwrap_or_default();
        let item = InstanceItem {
            index: index as i32,
            name: instance.name.clone().into(),
            group: group.clone().into(),
            icon: load_instance_icon(root, instance),
            initials: initials(&instance.name).into(),
            path: instance.path.display().to_string().into(),
            minecraft_version: instance
                .minecraft_version
                .clone()
                .unwrap_or_default()
                .into(),
        };
        grouped.entry(group).or_default().push(item);
    }

    let groups: Vec<InstanceGroup> = grouped
        .into_iter()
        .map(|(name, items)| InstanceGroup {
            name: if name.is_empty() {
                "Ungrouped".into()
            } else {
                name.into()
            },
            instances: ModelRc::from(Rc::new(VecModel::from(items))),
        })
        .collect();

    ModelRc::from(Rc::new(VecModel::from(groups)))
}

/// Prism stores user icons as files in `<root>/icons`; built-in icon keys have
/// no file on disk, so those instances fall back to the initials tile.
fn load_instance_icon(root: &Path, instance: &prism_data::Instance) -> Image {
    const EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "ico"];
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Some(key) = instance
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty() && *key != "default")
    {
        for dir in [root.join("icons"), instance.path.clone()] {
            for extension in EXTENSIONS {
                candidates.push(dir.join(format!("{key}.{extension}")));
            }
        }
    }
    candidates.push(instance.path.join("icon.png"));

    for path in candidates {
        if path.is_file()
            && let Ok(image) = Image::load_from_path(&path)
        {
            return image;
        }
    }

    Image::default()
}

fn initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace().take(2) {
        if let Some(first) = word.chars().next() {
            out.extend(first.to_uppercase());
        }
    }
    if out.is_empty() {
        "MC".to_string()
    } else {
        out
    }
}

fn open_folder(path: &Path) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(path).spawn();

    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();

    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

#[cfg(test)]
mod tests {
    use super::initials;

    #[test]
    fn builds_initials_from_name() {
        assert_eq!(initials("Fabric 1.21"), "F1");
        assert_eq!(initials("survival"), "S");
        assert_eq!(initials("   "), "MC");
    }
}

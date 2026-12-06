#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use slint::{ModelRc, VecModel};
use std::path::Path;
use std::rc::Rc;
use zeroize::Zeroizing;

mod ely_auth;
mod prism_data;
mod prism_paths;

slint::include_modules!();

fn main() -> Result<()> {
    let startup = std::time::Instant::now();
    let root = prism_paths::detect_launcher_root()?;
    let state = prism_data::load_fast(&root)?;
    let ely_accounts = ely_auth::load_sessions(&root).unwrap_or_default();
    let active_ely_account = ely_auth::load_active_session(&root).unwrap_or_default();

    let ui = AppWindow::new()?;
    ui.set_launcher_root(root.display().to_string().into());

    let instances: Vec<InstanceItem> = state
        .instances
        .iter()
        .map(|instance| InstanceItem {
            name: instance.name.clone().into(),
            group: instance.group.clone().unwrap_or_default().into(),
            icon: instance.icon.clone().unwrap_or_default().into(),
            path: instance.path.display().to_string().into(),
            minecraft_version: instance.minecraft_version.clone().unwrap_or_default().into(),
        })
        .collect();

    ui.set_instances(ModelRc::from(Rc::new(VecModel::from(instances))));
    ui.set_account_text(
        active_ely_account
            .map(|account| format!("Ely.by: {}", account.selected_profile.name))
            .unwrap_or_else(|| "No Ely.by account".into())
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
        ui.on_launch_requested(move |index| {
            if let Some(instance) = state.instances.get(index as usize)
                && let Some(ui) = weak.upgrade()
            {
                ui.set_status_text(
                    format!("Launch support is not implemented yet: {}", instance.name).into(),
                );
            }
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
            std::thread::spawn(move || {
                let result = ely_auth::authenticate(&root, &username, &password, &totp);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_login_busy(false);
                        ui.set_login_password("".into());
                        ui.set_login_totp("".into());
                        match result {
                            Ok(session) => {
                                let player = session.selected_profile.name;
                                ui.set_account_text(format!("Ely.by: {player}").into());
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

    {
        let weak = ui.as_weak();
        ui.on_settings_requested(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_status_text("Settings are not implemented yet".into());
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_add_instance_requested(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_status_text("Instance creation is not implemented yet".into());
            }
        });
    }

    ui.run()?;
    Ok(())
}

fn open_folder(path: &Path) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(path).spawn();

    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();

    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

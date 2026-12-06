#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use slint::{ModelRc, VecModel};
use std::rc::Rc;

mod prism_data;
mod prism_paths;

slint::include_modules!();

fn main() -> Result<()> {
    let startup = std::time::Instant::now();
    let root = prism_paths::detect_launcher_root()?;
    let state = prism_data::load_fast(&root)?;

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
    ui.set_status_text(
        format!(
            "{} instances, {} accounts loaded in {} ms",
            state.instances.len(),
            state.accounts.len(),
            startup.elapsed().as_millis()
        )
        .into(),
    );

    let state = Rc::new(state);

    {
        let state = Rc::clone(&state);
        ui.on_launch_requested(move |index| {
            if let Some(instance) = state.instances.get(index as usize) {
                eprintln!("launch requested for {}", instance.name);
                // TODO: wire this to the Rust Minecraft launch pipeline.
            }
        });
    }

    {
        let state = Rc::clone(&state);
        ui.on_open_folder_requested(move |index| {
            if let Some(instance) = state.instances.get(index as usize) {
                #[cfg(target_os = "windows")]
                let _ = std::process::Command::new("explorer").arg(&instance.path).spawn();

                #[cfg(target_os = "macos")]
                let _ = std::process::Command::new("open").arg(&instance.path).spawn();

                #[cfg(all(unix, not(target_os = "macos")))]
                let _ = std::process::Command::new("xdg-open").arg(&instance.path).spawn();
            }
        });
    }

    ui.on_settings_requested(|| eprintln!("settings requested"));
    ui.on_accounts_requested(|| eprintln!("accounts requested"));
    ui.on_add_instance_requested(|| eprintln!("add instance requested"));

    ui.run()?;
    Ok(())
}

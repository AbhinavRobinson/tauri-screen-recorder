#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod screenshot;

#[cfg(target_os = "macos")]
mod recording;

use std::{fs, path::PathBuf, time::SystemTime};
use tauri::Manager;

fn capture_directory(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .desktop_dir()
        .map_err(|error| error.to_string())?
        .join("Screen Recorder");
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Couldn't create {}: {error}", directory.display()))?;
    Ok(directory)
}

fn capture_timestamp() -> Result<u128, String> {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn take_screenshots(app: tauri::AppHandle) -> Result<Vec<PathBuf>, String> {
    let directory = capture_directory(&app)?;
    tauri::async_runtime::spawn_blocking(move || screenshot::capture(&directory))
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(target_os = "macos")]
#[tauri::command]
async fn start(app: tauri::AppHandle) -> Result<(), String> {
    let directory = capture_directory(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<recording::Recorder>().start(&directory)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(target_os = "macos")]
#[tauri::command]
async fn stop(app: tauri::AppHandle) -> Result<PathBuf, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<recording::Recorder>().stop())
        .await
        .map_err(|error| error.to_string())?
}

fn main() {
    let builder = tauri::Builder::default();

    #[cfg(target_os = "macos")]
    let builder = builder
        .manage(recording::Recorder::default())
        .invoke_handler(tauri::generate_handler![start, stop, take_screenshots]);

    #[cfg(not(target_os = "macos"))]
    let builder = builder.invoke_handler(tauri::generate_handler![take_screenshots]);

    builder
        .build(tauri::generate_context!())
        .expect("error while building Tauri application")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Exit = event {
                app.state::<recording::Recorder>().finish_on_exit();
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app, event);
        });
}

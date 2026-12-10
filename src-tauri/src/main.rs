#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod screenshot;

#[cfg(target_os = "macos")]
mod recording;

use std::{fs, ops::RangeInclusive, path::PathBuf, time::SystemTime};
use tauri::Manager;
use xcap::Monitor;

fn monitors() -> Result<Vec<Monitor>, String> {
    Monitor::all().map_err(|error| format!("Couldn't list displays: {error}"))
}

fn display_numbers(count: usize, display: Option<usize>) -> Result<RangeInclusive<usize>, String> {
    if count == 0 {
        return Err("No displays found.".into());
    }
    match display {
        Some(number) if (1..=count).contains(&number) => Ok(number..=number),
        Some(number) => Err(format!(
            "Display {number} is unavailable. Select another display."
        )),
        None => Ok(1..=count),
    }
}

#[tauri::command]
async fn display_count() -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(|| monitors().map(|monitors| monitors.len()))
        .await
        .map_err(|error| error.to_string())?
}

fn capture_directory(app: &tauri::AppHandle, save_folder: Option<&str>) -> Result<PathBuf, String> {
    let directory = match save_folder
        .map(str::trim)
        .filter(|folder| !folder.is_empty())
    {
        Some(folder) => {
            let folder = PathBuf::from(folder);
            if !folder.is_absolute() {
                return Err("Enter an absolute path to a save folder.".into());
            }
            folder
        }
        None => app
            .path()
            .desktop_dir()
            .map_err(|error| error.to_string())?
            .join("Screen Recorder"),
    };
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Couldn't use save folder {}: {error}", directory.display()))?;
    Ok(directory)
}

fn capture_timestamp() -> Result<u128, String> {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn take_screenshots(
    app: tauri::AppHandle,
    display: Option<usize>,
    save_folder: Option<String>,
) -> Result<Vec<PathBuf>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let directory = capture_directory(&app, save_folder.as_deref())?;
        screenshot::capture(&directory, display)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(target_os = "macos")]
#[tauri::command]
async fn take_window_screenshot(
    app: tauri::AppHandle,
    save_folder: Option<String>,
) -> Result<Option<PathBuf>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let directory = capture_directory(&app, save_folder.as_deref())?;
        screenshot::capture_window(&directory)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(target_os = "macos")]
#[tauri::command]
async fn start(
    app: tauri::AppHandle,
    display: usize,
    save_folder: Option<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        display_numbers(monitors()?.len(), Some(display))?;
        let directory = capture_directory(&app, save_folder.as_deref())?;
        app.state::<recording::Recorder>()
            .start(&directory, display)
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
        .invoke_handler(tauri::generate_handler![
            display_count,
            start,
            stop,
            take_screenshots,
            take_window_screenshot
        ]);

    #[cfg(not(target_os = "macos"))]
    let builder = builder.invoke_handler(tauri::generate_handler![display_count, take_screenshots]);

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

#[cfg(test)]
mod tests {
    use super::display_numbers;

    #[test]
    fn validates_display_selection() {
        assert_eq!(display_numbers(3, None).unwrap(), 1..=3);
        assert_eq!(display_numbers(3, Some(2)).unwrap(), 2..=2);
        assert!(display_numbers(0, None).is_err());
        assert!(display_numbers(3, Some(0)).is_err());
        assert!(display_numbers(3, Some(4)).is_err());
    }
}

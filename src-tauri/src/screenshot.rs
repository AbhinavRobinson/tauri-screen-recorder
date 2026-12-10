use std::{
    fs,
    path::{Path, PathBuf},
};
use xcap::Monitor;

pub fn capture(directory: &Path) -> Result<Vec<PathBuf>, String> {
    #[cfg(target_os = "macos")]
    crate::recording::check_permission()?;

    let monitors = Monitor::all().map_err(|error| format!("Couldn't list displays: {error}"))?;
    if monitors.is_empty() {
        return Err("No displays found.".into());
    }

    let timestamp = crate::capture_timestamp()?;
    let staging = tempfile::tempdir_in(directory).map_err(|error| error.to_string())?;
    let mut paths = Vec::with_capacity(monitors.len());
    for (index, _monitor) in monitors.iter().enumerate() {
        let number = index + 1;
        let file = staging
            .path()
            .join(format!("Screenshot-{timestamp}-{number}.png"));

        #[cfg(target_os = "macos")]
        let result = capture_display(number, &file);
        #[cfg(not(target_os = "macos"))]
        let result = _monitor
            .capture_image()
            .map_err(|error| error.to_string())
            .and_then(|image| image.save(&file).map_err(|error| error.to_string()));

        let path = result
            .and_then(|()| save_screenshot(directory, &file))
            .map_err(|error| {
                let detail = format!("Display {number}: {error}");
                if paths.is_empty() {
                    detail
                } else {
                    format!(
                        "{detail}. Earlier screenshots were saved in {}.",
                        directory.display()
                    )
                }
            })?;
        paths.push(path);
    }

    Ok(paths)
}

#[cfg(target_os = "macos")]
fn capture_display(number: usize, file: &Path) -> Result<(), String> {
    let output = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-t", "png", "-D", &number.to_string()])
        .arg(file)
        .output()
        .map_err(|error| format!("Couldn't run screencapture: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Screenshot failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn save_screenshot(directory: &Path, file: &Path) -> Result<PathBuf, String> {
    let path = directory.join(file.file_name().expect("screenshot filename"));
    fs::metadata(file)
        .and_then(|metadata| {
            if metadata.len() == 0 {
                return Err(std::io::Error::other("empty screenshot"));
            }
            fs::hard_link(file, &path)
        })
        .map_err(|error| format!("Couldn't save {}: {error}", path.display()))?;
    Ok(path)
}

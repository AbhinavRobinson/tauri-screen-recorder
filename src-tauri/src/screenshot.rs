use std::{
    fs,
    path::{Path, PathBuf},
};
pub fn capture(directory: &Path, display: Option<usize>) -> Result<Vec<PathBuf>, String> {
    let monitors = crate::monitors()?;
    let numbers = crate::display_numbers(monitors.len(), display)?;

    #[cfg(target_os = "macos")]
    crate::recording::check_permission()?;

    let timestamp = crate::capture_timestamp()?;
    let staging = tempfile::tempdir_in(directory).map_err(|error| error.to_string())?;
    let mut paths = Vec::new();
    for number in numbers {
        let file = staging
            .path()
            .join(format!("Screenshot-{timestamp}-{number}.png"));

        #[cfg(target_os = "macos")]
        let result = capture_display(number, &file);
        #[cfg(not(target_os = "macos"))]
        let result = monitors[number - 1]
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

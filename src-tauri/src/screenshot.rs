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
        let result = run_macos_capture(&["-D", &number.to_string()], &file);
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
pub fn capture_window(directory: &Path) -> Result<Option<PathBuf>, String> {
    crate::recording::check_permission()?;

    let timestamp = crate::capture_timestamp()?;
    let staging = tempfile::tempdir_in(directory).map_err(|error| error.to_string())?;
    let file = staging.path().join(format!("Window-{timestamp}.png"));
    run_macos_capture(&["-i", "-w"], &file)?;
    save_window_screenshot(directory, &file)
}

#[cfg(target_os = "macos")]
fn save_window_screenshot(directory: &Path, file: &Path) -> Result<Option<PathBuf>, String> {
    match file.try_exists() {
        Ok(true) => save_screenshot(directory, file).map(Some),
        Ok(false) => Ok(None), // Escape closes the picker without creating a file.
        Err(error) => Err(format!("Couldn't check the window screenshot: {error}")),
    }
}

#[cfg(target_os = "macos")]
fn run_macos_capture(args: &[&str], file: &Path) -> Result<(), String> {
    let output = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-t", "png"])
        .args(args)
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

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn window_capture_publishes_a_file_only_when_the_picker_writes_one() {
        let directory = tempfile::tempdir().unwrap();
        let staging = tempfile::tempdir_in(directory.path()).unwrap();
        let file = staging.path().join("Window.png");

        assert_eq!(
            save_window_screenshot(directory.path(), &file).unwrap(),
            None
        );
        fs::write(&file, b"screenshot fixture").unwrap();

        let saved = save_window_screenshot(directory.path(), &file).unwrap();
        assert_eq!(saved, Some(directory.path().join("Window.png")));
    }
}

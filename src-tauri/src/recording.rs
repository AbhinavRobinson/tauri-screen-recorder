use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub fn check_permission() -> Result<(), String> {
    if unsafe { CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess() } {
        Ok(())
    } else {
        Err(
            "Allow screen recording in System Settings → Privacy & Security, then reopen the app."
                .into(),
        )
    }
}

#[derive(Default)]
pub struct Recorder(Mutex<Option<Session>>);

struct Session {
    child: Child,
    staged_file: PathBuf,
    destination: PathBuf,
    staging: tempfile::TempDir,
}

impl Recorder {
    pub fn start(&self, directory: &Path, display: usize) -> Result<(), String> {
        let mut active = self.0.lock().map_err(|error| error.to_string())?;
        if active.is_some() {
            return Err("A recording is already active.".into());
        }
        check_permission()?;

        let staging = tempfile::tempdir_in(directory).map_err(|error| error.to_string())?;
        let staged_file = staging.path().join("recording.mov");
        let destination = directory.join(format!("Recording-{}.mov", crate::capture_timestamp()?));
        let child = Command::new("/usr/sbin/screencapture")
            .args(["-x", "-v", "-D", &display.to_string()])
            .arg(&staged_file)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|error| format!("Couldn't start screen recording: {error}"))?;
        let mut session = Session {
            child,
            staged_file,
            destination,
            staging,
        };

        thread::sleep(Duration::from_millis(400));
        if let Some(status) = session
            .child
            .try_wait()
            .map_err(|error| error.to_string())?
        {
            return Err(format!("Screen recording closed before it started ({status}). Check screen recording permission."));
        }
        *active = Some(session);
        Ok(())
    }

    pub fn stop(&self) -> Result<PathBuf, String> {
        let mut active = self.0.lock().map_err(|error| error.to_string())?;
        active.take().ok_or("No recording is active.")?.finish()
    }

    pub fn finish_on_exit(&self) {
        if let Ok(mut active) = self.0.lock() {
            if let Some(session) = active.take() {
                if let Err(error) = session.finish() {
                    eprintln!("{error}");
                }
            }
        }
    }
}

impl Session {
    fn finish(mut self) -> Result<PathBuf, String> {
        if self
            .child
            .try_wait()
            .map_err(|error| error.to_string())?
            .is_none()
        {
            // SIGINT asks screencapture to finish writing the MOV before it exits.
            Command::new("/bin/kill")
                .args(["-INT", &self.child.id().to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|error| format!("Couldn't stop screen recording: {error}"))?;
        }

        let deadline = Instant::now() + Duration::from_secs(15);
        let status = loop {
            if let Some(status) = self.child.try_wait().map_err(|error| error.to_string())? {
                break status;
            }
            if Instant::now() >= deadline {
                return Err("Screen recording did not finish saving within 15 seconds.".into());
            }
            thread::sleep(Duration::from_millis(50));
        };
        if !status.success() {
            return Err(format!("Screen recording failed ({status})."));
        }

        if fs::metadata(&self.staged_file).map_or(true, |metadata| metadata.len() == 0) {
            return Err("No video was saved. Check screen recording permission and record for at least one second.".into());
        }

        if let Err(error) = fs::hard_link(&self.staged_file, &self.destination) {
            self.staging.disable_cleanup(true);
            return Err(format!(
                "Couldn't save {}: {error}. The recording is still at {}.",
                self.destination.display(),
                self.staged_file.display()
            ));
        }
        Ok(self.destination.clone())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_waits_for_the_recorder_to_finish_saving() {
        let directory = tempfile::tempdir().unwrap();
        let staging = tempfile::tempdir_in(directory.path()).unwrap();
        let staged_file = staging.path().join("recording.mov");
        let destination = directory.path().join("saved.mov");
        let ready = staging.path().join("ready");
        let child = Command::new("/bin/sh")
            .args([
                "-c",
                r#"trap 'printf movie > "$1"; exit 0' INT
                touch "$2"
                while :; do sleep 0.05; done"#,
                "test",
            ])
            .arg(&staged_file)
            .arg(&ready)
            .spawn()
            .unwrap();
        let session = Session {
            child,
            staged_file,
            destination: destination.clone(),
            staging,
        };
        let deadline = Instant::now() + Duration::from_secs(3);
        while !ready.exists() {
            assert!(Instant::now() < deadline, "test recorder never started");
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(session.finish().unwrap(), destination);
        assert_eq!(fs::read(destination).unwrap(), b"movie");
    }
}

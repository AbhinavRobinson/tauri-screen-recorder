# Tauri Screen Recorder

**Project status** · Complete

Record your primary display on macOS or take screenshots of every detected display. Captures are saved to your Desktop.

## Run locally

Run the desktop app from the project directory:

```sh
pnpm install --frozen-lockfile
pnpm tdev
```

## Capture your screen

- **Start recording** captures the primary display on macOS. Select **Stop and save** to finish the MOV file. Recordings are video-only.
- **Take screenshots** saves a PNG for each detected display.
- Both actions save to **Desktop → Screen Recorder** and show the saved paths in the app.

On macOS, allow screen recording under **System Settings → Privacy & Security** and reopen the app if prompted.

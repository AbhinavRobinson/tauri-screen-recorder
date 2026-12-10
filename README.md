# Tauri Screen Recorder

**Project status** · Complete

Record a display on macOS or take screenshots of one or all detected displays.

## Run locally

Run the desktop app from the project directory:

```sh
pnpm install --frozen-lockfile
pnpm tdev
```

## Capture your screen

- Choose a display from the **Display** menu. On macOS, **Start recording** records that display. Select **Stop and save** to finish the video-only MOV file.
- **Take screenshots** saves a PNG of the selected display. Choose **All displays** to save one PNG per display.
- Enter an absolute path in **Save folder (optional)** to save captures to a different folder. Leave it blank to save to **Desktop → Screen Recorder**. The app creates the folder if needed and shows the saved paths.

On macOS, allow screen recording under **System Settings → Privacy & Security** and reopen the app if prompted.

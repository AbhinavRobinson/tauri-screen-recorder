# Tauri Screen Recorder

**Project status** · Complete

A desktop app for recording a selected display on macOS and taking PNG screenshots of one or all detected displays.

![Screen Recorder on macOS showing the display picker, optional save folder, and capture controls](./demo.jpeg)

*Screen Recorder captured this screenshot of its own window.*

## Run locally

You’ll need Node.js 20.19+ on the 20.x line or Node.js 22.12+, pnpm, and Rust 1.92 or newer. On macOS, install the Xcode Command Line Tools if needed with `xcode-select --install`.

From the project root, run:

```sh
pnpm install --frozen-lockfile
pnpm tdev
```

This starts the frontend dev server and opens the Tauri desktop window.

## Capture your screen

1. Open the **Display** menu and choose the screen you want to capture. **All displays** is available for screenshots.
2. Leave **Save folder** blank to use **Desktop → Screen Recorder**, or enter an absolute folder path. The app creates the folder if needed.
3. Click **Record**, then **Stop** to save a video-only MOV on macOS. Click **Screenshot** to save one PNG per selected display.

On macOS, use **Window** to save a PNG of a single app window. Click the window in the system picker, or press **Esc** to cancel.

The app shows the saved paths when the capture finishes.

On macOS, if capture is blocked, allow screen recording in **System Settings → Privacy & Security → Screen & System Audio Recording**, then reopen the app.

## Build the desktop app

After installing dependencies, run:

```sh
pnpm tauri build
```

Tauri writes the platform bundles to `src-tauri/target/release/bundle/`. For a local debug executable without an installer, run `pnpm tauri build --debug --no-bundle`.

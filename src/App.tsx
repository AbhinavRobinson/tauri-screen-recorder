import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import "./App.css";

const icons = {
  monitor: <><rect x="3" y="4" width="18" height="13" rx="3" /><path d="M8 21h8m-4-4v4" /></>,
  folder: <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" />,
  camera: <><path d="M8 6l1.5-2h5L16 6h3a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2Z" /><circle cx="12" cy="13" r="3" /></>,
  window: <><rect x="3" y="4" width="18" height="16" rx="3" /><path d="M3 9h18M7 6.5h.01m3 0h.01" /></>,
  record: <circle cx="12" cy="12" r="6" fill="currentColor" stroke="none" />,
  stop: <rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor" stroke="none" />,
  chevron: <path d="m6 9 6 6 6-6" />,
  check: <path d="m5 12 4 4L19 6" />,
  alert: <><circle cx="12" cy="12" r="9" /><path d="M12 8v4m0 4h.01" /></>,
};

function Icon({ name }: { name: keyof typeof icons }) {
  return (
    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
      {icons[name]}
    </svg>
  );
}

function App() {
  const native = isTauri();
  const mac = /Mac/.test(navigator.platform);
  const canRecord = native && mac;
  const [displayCount, setDisplayCount] = useState<number | null>(null);
  const [selectedDisplay, setSelectedDisplay] = useState<number | null>(1);
  const [saveFolder, setSaveFolder] = useState("");
  const [recordingDisplay, setRecordingDisplay] = useState<number | null>(null);
  const [displayError, setDisplayError] = useState("");
  const [busyMessage, setBusyMessage] = useState("");
  const [saved, setSaved] = useState<string[]>([]);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!native) return;

    let request = 0;
    async function refreshDisplays() {
      const current = ++request;
      try {
        const count = await invoke<number>("display_count");
        if (current !== request) return;
        setDisplayCount(count);
        setDisplayError("");
      } catch (error) {
        if (current === request) {
          setDisplayCount(0);
          setDisplayError(String(error));
        }
      }
    }

    void refreshDisplays();
    window.addEventListener("focus", refreshDisplays);
    return () => {
      request++;
      window.removeEventListener("focus", refreshDisplays);
    };
  }, [native]);

  async function run(action: () => Promise<void>, message = "Working…") {
    setBusyMessage(message);
    setError("");
    setSaved([]);
    try {
      await action();
    } catch (error) {
      setError(String(error));
    } finally {
      setBusyMessage("");
    }
  }

  async function startRecording() {
    if (selectedDisplay === null) return;
    await invoke("start", { display: selectedDisplay, saveFolder });
    setRecordingDisplay(selectedDisplay);
  }

  async function stopRecording() {
    try {
      setSaved([await invoke<string>("stop")]);
    } finally {
      setRecordingDisplay(null);
    }
  }

  async function takeScreenshots() {
    setSaved(await invoke<string[]>("take_screenshots", { display: selectedDisplay, saveFolder }));
  }

  async function takeWindowScreenshot() {
    const path = await invoke<string | null>("take_window_screenshot", { saveFolder });
    if (path) setSaved([path]);
  }

  const busy = Boolean(busyMessage);
  const hasDisplays = (displayCount ?? 0) > 0;
  const canCapture = hasDisplays && (selectedDisplay === null || selectedDisplay <= (displayCount ?? 0));
  const recording = recordingDisplay !== null;

  const captureDisabled = !native || !canCapture || busy;

  return (
    <main className="recorder">
      <header className="recorder-header">
        <div className="app-mark"><Icon name="monitor" /></div>
        <h1>Screen Recorder</h1>
      </header>

      <section className="capture-panel" aria-label="Capture controls">
        <div className="setting">
          <div className="setting-icon"><Icon name="monitor" /></div>
          <div className="setting-body">
            <label htmlFor="display">Display</label>
            <div className="select-field">
              <select
                id="display"
                disabled={!hasDisplays || busy || recording}
                value={hasDisplays ? (selectedDisplay ?? "all") : ""}
                onChange={(event) => setSelectedDisplay(event.target.value === "all" ? null : Number(event.target.value))}
              >
                {!hasDisplays && (
                  <option value="">
                    {!native ? "Desktop app required" : displayCount === null ? "Finding displays…" : "No displays available"}
                  </option>
                )}
                {hasDisplays && !canCapture && (
                  <option value={selectedDisplay ?? ""} disabled>Display {selectedDisplay} (unavailable)</option>
                )}
                {Array.from({ length: displayCount ?? 0 }, (_, index) => (
                  <option key={index + 1} value={index + 1}>
                    Display {index + 1}{mac && index === 0 ? " (primary)" : ""}
                  </option>
                ))}
                {hasDisplays && <option value="all">All displays (screenshots only)</option>}
              </select>
              <Icon name="chevron" />
            </div>
          </div>
        </div>

        <div className="setting">
          <div className="setting-icon"><Icon name="folder" /></div>
          <div className="setting-body">
            <label htmlFor="save-folder">Save folder <span>Optional</span></label>
            <input
              id="save-folder"
              type="text"
              value={saveFolder}
              placeholder="Desktop / Screen Recorder"
              aria-describedby="save-folder-help"
              autoComplete="off"
              spellCheck={false}
              disabled={!native || busy || recording}
              onChange={(event) => setSaveFolder(event.target.value)}
            />
            <small id="save-folder-help">Enter a full folder path to change where captures are saved.</small>
          </div>
        </div>

        <div className={mac ? "capture-actions capture-actions-with-window" : "capture-actions"}>
          {recording ? (
            <button className="capture-button stop-button" disabled={busy} onClick={() => void run(stopRecording)}>
              <Icon name="stop" /> Stop
            </button>
          ) : (
            <button
              className="capture-button record-button"
              disabled={!canRecord || captureDisabled || selectedDisplay === null}
              onClick={() => void run(startRecording)}
            >
              <Icon name="record" /> Record
            </button>
          )}
          <button className="capture-button screenshot-button" disabled={captureDisabled} onClick={() => void run(takeScreenshots)}>
            <Icon name="camera" /> Screenshot
          </button>
          {mac && (
            <button
              className="capture-button screenshot-button"
              disabled={!native || busy}
              onClick={() => void run(takeWindowScreenshot, "Click a window to capture it, or press Esc to cancel.")}
            >
              <Icon name="window" /> Window
            </button>
          )}
        </div>
      </section>

      <div className="capture-feedback" role="status">
        {recording && <p className="recording-status"><i aria-hidden="true" /> Recording display {recordingDisplay}</p>}
        {busy && <p>{busyMessage}</p>}
        {!native && <p>Open the desktop app to capture your screen.</p>}
        {native && !canRecord && <p>Video recording is available on macOS.</p>}
        {saved.length > 0 && (
          <div className="saved-notice">
            <Icon name="check" />
            <div>
              <p>Capture saved</p>
              <ul>{saved.map((path) => <li key={path}>{path}</li>)}</ul>
            </div>
          </div>
        )}
      </div>
      {[error, displayError].filter(Boolean).map((message, index) => (
        <p className="capture-error" role="alert" key={index}><Icon name="alert" /> {message}</p>
      ))}
    </main>
  );
}

export default App;

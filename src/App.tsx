import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import "./App.css";

function App() {
  const native = isTauri();
  const mac = /Mac/.test(navigator.platform);
  const canRecord = native && mac;
  const [displayCount, setDisplayCount] = useState<number | null>(null);
  const [selectedDisplay, setSelectedDisplay] = useState<number | null>(1);
  const [saveFolder, setSaveFolder] = useState("");
  const [recordingDisplay, setRecordingDisplay] = useState<number | null>(null);
  const [displayError, setDisplayError] = useState("");
  const [busy, setBusy] = useState(false);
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

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError("");
    setSaved([]);
    try {
      await action();
    } catch (error) {
      setError(String(error));
    } finally {
      setBusy(false);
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

  const hasDisplays = (displayCount ?? 0) > 0;
  const canCapture = hasDisplays && (selectedDisplay === null || selectedDisplay <= (displayCount ?? 0));
  const recording = recordingDisplay !== null;

  return (
    <main className="content">
      <h1>Screen Recorder</h1>
      <hr />
      {native && (
        <label className="display-picker">
          Display
          <select
            disabled={!hasDisplays || busy || recording}
            value={hasDisplays ? (selectedDisplay ?? "all") : ""}
            onChange={(event) => setSelectedDisplay(event.target.value === "all" ? null : Number(event.target.value))}
          >
            {!hasDisplays && (
              <option value="">{displayCount === null ? "Finding displays…" : "No displays available"}</option>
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
        </label>
      )}
      {native && (
        <div className="save-folder">
          <label htmlFor="save-folder">Save folder (optional)</label>
          <input
            id="save-folder"
            type="text"
            value={saveFolder}
            placeholder="Desktop → Screen Recorder"
            aria-describedby="save-folder-help"
            autoComplete="off"
            spellCheck={false}
            disabled={busy || recording}
            onChange={(event) => setSaveFolder(event.target.value)}
          />
          <small id="save-folder-help">Enter an absolute folder path, or leave blank to use the default.</small>
        </div>
      )}
      <div className="actions">
        <button className="primary" disabled={!canRecord || !canCapture || busy || recording || selectedDisplay === null}
          onClick={() => void run(startRecording)}>
          Start recording
        </button>
        <button className="warning" disabled={!canRecord || busy || !recording}
          onClick={() => void run(stopRecording)}>
          Stop and save
        </button>
        <button disabled={!native || !canCapture || busy} onClick={() => void run(takeScreenshots)}>
          Take screenshots
        </button>
      </div>
      {!native && <p>Open the desktop app to capture your screen.</p>}
      {native && !canRecord && <p>Video recording is available on macOS.</p>}
      <div role="status" className="capture-status">
        {recording && <p><span className="recording" aria-hidden="true">🔴</span> Recording display {recordingDisplay}</p>}
        {saved.length > 0 && (
          <>
            <p>Saved</p>
            <ul>{saved.map((path) => <li key={path}>{path}</li>)}</ul>
          </>
        )}
      </div>
      {error && <p className="capture-status" role="alert">{error}</p>}
      {displayError && <p className="capture-status" role="alert">{displayError}</p>}
    </main>
  );
}

export default App;

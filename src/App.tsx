import { invoke, isTauri } from "@tauri-apps/api/core";
import { useState } from "react";
import "./App.css";

function App() {
  const native = isTauri();
  const canRecord = native && /Mac/.test(navigator.platform);
  const [recording, setRecording] = useState(false);
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState<string[]>([]);
  const [error, setError] = useState("");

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
    await invoke("start");
    setRecording(true);
  }

  async function stopRecording() {
    try {
      setSaved([await invoke<string>("stop")]);
    } finally {
      setRecording(false);
    }
  }

  async function takeScreenshots() {
    setSaved(await invoke<string[]>("take_screenshots"));
  }

  return (
    <main className="content">
      <h1>Screen Recorder</h1>
      <p>Captures are saved in Desktop → Screen Recorder.</p>
      <hr />
      <div className="actions">
        <button className="primary" disabled={!canRecord || busy || recording}
          onClick={() => void run(startRecording)}>
          Start recording
        </button>
        <button className="warning" disabled={!canRecord || busy || !recording}
          onClick={() => void run(stopRecording)}>
          Stop and save
        </button>
        <button disabled={!native || busy} onClick={() => void run(takeScreenshots)}>
          Take screenshots
        </button>
      </div>
      {!native && <p>Open the desktop app to capture your screen.</p>}
      {native && !canRecord && <p>Video recording is available on macOS.</p>}
      <div role="status" className="capture-status">
        {recording && <p><span className="recording" aria-hidden="true">🔴</span> Recording primary display</p>}
        {saved.length > 0 && (
          <>
            <p>Saved</p>
            <ul>{saved.map((path) => <li key={path}>{path}</li>)}</ul>
          </>
        )}
      </div>
      {error && <p className="capture-status" role="alert">{error}</p>}
    </main>
  );
}

export default App;

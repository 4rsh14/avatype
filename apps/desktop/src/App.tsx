import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { strings, UiLang } from "./i18n";
import { DICTATION_LANGUAGES } from "./languages";

interface Status {
  model_installed: boolean;
  model_dir: string;
  dictating: boolean;
}

interface PackInfo {
  id: string;
  languages: string[];
  total_bytes: number;
  installed: boolean;
  default: boolean;
}

interface HistoryEntry {
  at: number;
  language: string;
  text: string;
  duration_s: number;
}

export default function App() {
  const [uiLang, setUiLang] = useState<UiLang>("fa");
  const t = strings[uiLang];
  const [status, setStatus] = useState<Status | null>(null);
  const [dictating, setDictating] = useState(false);
  const [liveText, setLiveText] = useState("");
  const [finalText, setFinalText] = useState("");
  const [level, setLevel] = useState(0);
  const [lang, setLang] = useState<string>("auto");
  const [packId, setPackId] = useState<string>("en-fa");
  const [packs, setPacks] = useState<PackInfo[]>([]);
  const [downloadPct, setDownloadPct] = useState<number | null>(null);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const committed = useRef("");

  const refresh = useCallback(async () => {
    try {
      setStatus(await invoke<Status>("get_status", { packId }));
      setPacks(await invoke<PackInfo[]>("list_packs"));
      setHistory(await invoke<HistoryEntry[]>("get_history"));
    } catch (e) {
      setError(String(e));
    }
  }, [packId]);

  useEffect(() => {
    document.documentElement.lang = uiLang;
    document.documentElement.dir = uiLang === "fa" ? "rtl" : "ltr";
  }, [uiLang]);

  useEffect(() => {
    refresh();
    const unlisteners = [
      listen<{ kind: string; text: string }>("dictation-text", (e) => {
        if (e.payload.kind === "commit") {
          committed.current = e.payload.text;
          setLiveText(e.payload.text);
        } else if (e.payload.kind === "partial") {
          setLiveText(
            committed.current ? `${committed.current} ${e.payload.text}` : e.payload.text,
          );
        } else if (e.payload.kind === "final") {
          setFinalText(e.payload.text);
          setLiveText("");
          committed.current = "";
          setDictating(false);
          refresh();
        }
      }),
      listen<number>("mic-level", (e) => setLevel(e.payload)),
      listen<{ done: number; total: number }>("model-progress", (e) => {
        setDownloadPct(Math.round((e.payload.done / e.payload.total) * 100));
      }),
      listen<string>("dictation-error", (e) => {
        setError(e.payload);
        setDictating(false);
      }),
    ];
    return () => {
      unlisteners.forEach((p) => p.then((f) => f()));
    };
  }, [refresh]);

  const toggle = async () => {
    setError(null);
    try {
      if (dictating) {
        await invoke("stop_dictation");
      } else {
        committed.current = "";
        setLiveText("");
        await invoke("start_dictation", { lang, packId });
        setDictating(true);
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const download = async () => {
    setError(null);
    setDownloadPct(0);
    try {
      await invoke("download_model", { packId });
      setDownloadPct(null);
      refresh();
    } catch (e) {
      setError(String(e));
      setDownloadPct(null);
    }
  };

  return (
    <main className="app">
      <header>
        <div>
          <h1>{t.appName}</h1>
          <p className="tagline">{t.tagline}</p>
        </div>
        <button
          className="ghost"
          onClick={() => setUiLang(uiLang === "fa" ? "en" : "fa")}
          aria-label={t.uiLanguage}
        >
          {uiLang === "fa" ? "EN" : "فا"}
        </button>
      </header>

      {status && !status.model_installed && (
        <section className="card warn">
          <p>{t.modelMissing}</p>
          <button onClick={download} disabled={downloadPct !== null}>
            {downloadPct !== null ? `${t.downloading} ${downloadPct}%` : t.downloadModel}
          </button>
          {downloadPct !== null && (
            <div className="bar"><div style={{ width: `${downloadPct}%` }} /></div>
          )}
        </section>
      )}

      <section className="card">
        <div className="row">
          <label>
            {t.modelPack}
            <select
              value={packId}
              onChange={(e) => {
                setPackId(e.target.value);
                setLang("auto");
              }}
            >
              {packs.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.id} · {(p.total_bytes / 1e6).toFixed(0)} MB{p.installed ? " ✓" : ""}
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className="row">
          <label>
            {t.language}
            <select value={lang} onChange={(e) => setLang(e.target.value)}>
              <option value="auto">{t.auto}</option>
              {DICTATION_LANGUAGES.filter((l) =>
                (packs.find((p) => p.id === packId)?.languages ?? ["en", "fa"]).includes(l.code),
              ).map((l) => (
                <option key={l.code} value={l.code}>
                  {l.native} ({l.english})
                </option>
              ))}
            </select>
          </label>
          <span className={dictating ? "badge live" : "badge"}>
            {dictating ? t.listening : t.ready}
          </span>
        </div>

        <button
          className={dictating ? "mic recording" : "mic"}
          onClick={toggle}
          disabled={!status?.model_installed}
          style={{ boxShadow: dictating ? `0 0 0 ${8 + level * 40}px rgba(124,92,255,.18)` : undefined }}
        >
          {dictating ? t.stop : t.start}
        </button>

        <div className="transcript" dir="auto">
          {liveText || finalText || "…"}
        </div>
        {finalText && (
          <button className="ghost" onClick={() => navigator.clipboard.writeText(finalText)}>
            {t.copy}
          </button>
        )}
        <p className="hint">{t.hotkeyHint}</p>
        {error && <p className="error">{error}</p>}
      </section>

      <section className="card">
        <div className="row">
          <h2>{t.history}</h2>
          <button
            className="ghost"
            onClick={async () => {
              await invoke("clear_history");
              refresh();
            }}
          >
            {t.clearHistory}
          </button>
        </div>
        <ul className="history">
          {[...history].reverse().map((h, i) => (
            <li key={i} dir="auto">{h.text}</li>
          ))}
        </ul>
      </section>

      <footer>{t.privacy}</footer>
    </main>
  );
}

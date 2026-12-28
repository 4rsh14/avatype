import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { strings, UiLang } from "./i18n";
import { DICTATION_LANGUAGES } from "./languages";

interface Status {
  model_installed: boolean;
  model_dir: string;
  dictating: boolean;
  pack_id: string;
  lang: string;
  downloading: boolean;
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

interface SettingsDto {
  ui_language: string;
  dictation_language: string;
  model_pack: string;
  hotkey: string;
  push_to_talk: boolean;
  insert_text: boolean;
  clipboard_fallback: boolean;
  start_on_login: boolean;
  keep_history: boolean;
  dictionary: [string, string][];
  mic_device: string | null;
}

interface ProgressPayload {
  done: number;
  total: number;
  percent: number;
  phase: string;
  file: string;
}

export default function App() {
  const [settings, setSettings] = useState<SettingsDto | null>(null);
  const uiLang: UiLang = settings?.ui_language === "en" ? "en" : "fa";
  const t = strings[uiLang];
  const [status, setStatus] = useState<Status | null>(null);
  const [dictating, setDictating] = useState(false);
  const [liveText, setLiveText] = useState("");
  const [finalText, setFinalText] = useState("");
  const [level, setLevel] = useState(0);
  const [packs, setPacks] = useState<PackInfo[]>([]);
  const [mics, setMics] = useState<string[]>([]);
  const [downloadPct, setDownloadPct] = useState<number | null>(null);
  const [downloadFailed, setDownloadFailed] = useState(false);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [dictText, setDictText] = useState("");
  const committed = useRef("");
  const peakPct = useRef(0);

  const packId = settings?.model_pack ?? "";
  const lang = settings?.dictation_language ?? "auto";
  const anyInstalled = packs.some((p) => p.installed);
  const firstRun = packs.length > 0 && !anyInstalled;

  const refresh = useCallback(async () => {
    try {
      const [st, pk, hist, m] = await Promise.all([
        invoke<Status>("get_status"),
        invoke<PackInfo[]>("list_packs"),
        invoke<HistoryEntry[]>("get_history"),
        invoke<string[]>("list_microphones").catch(() => [] as string[]),
      ]);
      setStatus(st);
      setDictating(st.dictating);
      setPacks(pk);
      setHistory(hist);
      setMics(m);
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const loadSettings = useCallback(async () => {
    try {
      const s = await invoke<SettingsDto>("get_settings");
      setSettings(s);
      setDictText(s.dictionary.map(([a, b]) => `${a} => ${b}`).join("\n"));
    } catch (e) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    document.documentElement.lang = uiLang;
    document.documentElement.dir = uiLang === "fa" ? "rtl" : "ltr";
  }, [uiLang]);

  useEffect(() => {
    loadSettings();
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
        } else if (e.payload.kind === "final" || e.payload.kind === "cancelled") {
          if (e.payload.kind === "final") setFinalText(e.payload.text);
          setLiveText("");
          committed.current = "";
          setDictating(false);
          refresh();
        }
      }),
      listen<boolean>("dictation-state", (e) => setDictating(e.payload)),
      listen<number>("mic-level", (e) => setLevel(e.payload)),
      listen<ProgressPayload>("model-progress", (e) => {
        // Rust reports monotonic percent; clamp + never regress here too.
        const pct = Math.max(0, Math.min(100, e.payload.percent));
        peakPct.current = Math.max(peakPct.current, pct);
        setDownloadPct(peakPct.current);
      }),
      listen<string>("dictation-error", (e) => {
        setError(e.payload);
        setDictating(false);
      }),
      listen<string>("dictation-warning", (e) => setNotice(e.payload)),
      listen<string>("settings-warning", (e) => setNotice(e.payload)),
    ];
    return () => {
      unlisteners.forEach((p) => p.then((f) => f()));
    };
  }, [refresh, loadSettings]);

  // Pack/language selection is persisted in Rust immediately, so the
  // hotkey, tray and --toggle use exactly what is shown here.
  const changeSelection = async (nextPack: string, nextLang: string) => {
    setError(null);
    try {
      const s = await invoke<SettingsDto>("set_selection", {
        packId: nextPack,
        lang: nextLang,
      });
      setSettings(s);
      refresh();
    } catch (e) {
      setError(String(e));
      loadSettings();
    }
  };

  const toggle = async () => {
    setError(null);
    try {
      if (dictating) {
        await invoke("stop_dictation");
      } else {
        committed.current = "";
        setLiveText("");
        await invoke("start_dictation", {});
        setDictating(true);
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const download = async () => {
    if (downloadPct !== null) return; // no duplicate downloads
    setError(null);
    setDownloadFailed(false);
    peakPct.current = 0;
    setDownloadPct(0);
    try {
      await invoke("download_model", { packId });
      setDownloadPct(null);
      refresh();
    } catch (e) {
      setError(String(e));
      setDownloadFailed(true);
      setDownloadPct(null);
    }
  };

  const saveSettings = async () => {
    if (!settings) return;
    setError(null);
    setNotice(null);
    const dictionary = dictText
      .split("\n")
      .map((line) => line.split("=>").map((x) => x.trim()))
      .filter((parts) => parts.length === 2 && parts[0])
      .map((parts) => [parts[0], parts[1]] as [string, string]);
    try {
      const s = await invoke<SettingsDto>("save_settings", {
        settings: { ...settings, dictionary },
      });
      setSettings(s);
      setNotice(t.settingsSaved);
      refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const patch = (p: Partial<SettingsDto>) =>
    setSettings((s) => (s ? { ...s, ...p } : s));

  const packLanguages = packs.find((p) => p.id === packId)?.languages ?? [];

  const downloadBlock = (
    <>
      <div className="row">
        <button onClick={download} disabled={downloadPct !== null}>
          {downloadPct !== null
            ? `${t.downloading} ${downloadPct}%`
            : downloadFailed
              ? t.retryDownload
              : t.downloadModel}
        </button>
        {downloadPct !== null && (
          <button
            className="ghost"
            onClick={() => invoke("cancel_download").catch(() => {})}
          >
            {t.cancelDownload}
          </button>
        )}
      </div>
      {downloadPct !== null && (
        <div className="bar">
          <div style={{ width: `${downloadPct}%` }} />
        </div>
      )}
    </>
  );

  return (
    <main className="app">
      <header>
        <div>
          <h1>{t.appName}</h1>
          <p className="tagline">{t.tagline}</p>
        </div>
        <button
          className="ghost"
          onClick={async () => {
            if (!settings) return;
            const next = { ...settings, ui_language: uiLang === "fa" ? "en" : "fa" };
            setSettings(next);
            try {
              setSettings(
                await invoke<SettingsDto>("save_settings", { settings: next }),
              );
            } catch (e) {
              setError(String(e));
            }
          }}
          aria-label={t.uiLanguage}
        >
          {uiLang === "fa" ? "EN" : "فا"}
        </button>
      </header>

      {firstRun && (
        <section className="card warn">
          <h2>{t.firstRunTitle}</h2>
          <p>{t.firstRunBody}</p>
          {downloadBlock}
        </section>
      )}
      {!firstRun && status && !status.model_installed && (
        <section className="card warn">
          <p>{t.modelMissing}</p>
          {downloadBlock}
        </section>
      )}

      <section className="card">
        <div className="row">
          <label>
            {t.modelPack}
            <select
              value={packId}
              disabled={dictating}
              onChange={(e) => changeSelection(e.target.value, "auto")}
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
            <select
              value={lang}
              disabled={dictating}
              onChange={(e) => changeSelection(packId, e.target.value)}
            >
              <option value="auto">{t.auto}</option>
              {DICTATION_LANGUAGES.filter((l) => packLanguages.includes(l.code)).map((l) => (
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
        {dictating && <p className="hint">{t.selectionLocked}</p>}

        <button
          className={dictating ? "mic recording" : "mic"}
          onClick={toggle}
          disabled={!status?.model_installed}
          style={{ boxShadow: dictating ? `0 0 0 ${8 + level * 40}px rgba(124,92,255,.18)` : undefined }}
        >
          {dictating ? t.stop : t.start}
        </button>
        {dictating && (
          <button
            className="ghost"
            onClick={() => invoke("cancel_dictation").catch(() => {})}
          >
            {t.cancel}
          </button>
        )}

        <div className="transcript" dir="auto">
          {liveText || finalText || "…"}
        </div>
        {finalText && (
          <button className="ghost" onClick={() => navigator.clipboard.writeText(finalText)}>
            {t.copy}
          </button>
        )}
        <p className="hint">{t.hotkeyHint}</p>
        {notice && <p className="hint">{notice}</p>}
        {error && <p className="error">{error}</p>}
      </section>

      {settings && (
        <section className="card">
          <h2>{t.settings}</h2>
          <label className="field">
            {t.uiLanguage}
            <select
              value={uiLang}
              onChange={(e) => patch({ ui_language: e.target.value })}
            >
              <option value="fa">فارسی</option>
              <option value="en">English</option>
            </select>
          </label>
          <label className="field">
            {t.microphone}
            <select
              value={settings.mic_device ?? ""}
              onChange={(e) => patch({ mic_device: e.target.value || null })}
            >
              <option value="">{t.defaultMicrophone}</option>
              {mics.map((m) => (
                <option key={m} value={m}>
                  {m}
                </option>
              ))}
              {settings.mic_device && !mics.includes(settings.mic_device) && (
                <option value={settings.mic_device}>{settings.mic_device}</option>
              )}
            </select>
          </label>
          <label className="field">
            {t.hotkey}
            <input
              value={settings.hotkey}
              onChange={(e) => patch({ hotkey: e.target.value })}
              dir="ltr"
            />
          </label>
          {(
            [
              ["push_to_talk", t.pushToTalk],
              ["insert_text", t.insertText],
              ["clipboard_fallback", t.clipboardFallback],
              ["start_on_login", t.startOnLogin],
              ["keep_history", t.keepHistory],
            ] as [keyof SettingsDto, string][]
          ).map(([key, label]) => (
            <label key={key} className="check">
              <input
                type="checkbox"
                checked={Boolean(settings[key])}
                onChange={(e) => patch({ [key]: e.target.checked } as Partial<SettingsDto>)}
              />
              {label}
            </label>
          ))}
          <label className="field">
            {t.dictionary}
            <textarea
              value={dictText}
              onChange={(e) => setDictText(e.target.value)}
              rows={4}
              dir="auto"
            />
          </label>
          <button onClick={saveSettings}>{t.saveSettings}</button>
        </section>
      )}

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
        {settings && !settings.keep_history ? (
          <p className="hint">{t.historyOff}</p>
        ) : (
          <ul className="history">
            {[...history].reverse().map((h, i) => (
              <li key={i} dir="auto">{h.text}</li>
            ))}
          </ul>
        )}
      </section>

      <footer>{t.privacy}</footer>
    </main>
  );
}

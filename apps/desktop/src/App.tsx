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

interface InsertionDiagnostics {
  session: string;
  wl_copy: boolean;
  wtype: boolean;
  ydotool: boolean;
  enigo: boolean;
  method: string;
}

interface InsertionResult {
  outcome: "inserted" | "pasted" | "copied-only" | "failed";
  detail: string | null;
}

const LANG_BY_CODE = new Map(DICTATION_LANGUAGES.map((l) => [l.code, l]));

/** Pack languages in display order: Persian first, then English,
 *  then the rest in manifest order (fa/en are first-class here). */
function orderedPackLanguages(pack: PackInfo): string[] {
  const rank = (code: string) => (code === "fa" ? 0 : code === "en" ? 1 : 2);
  return [...pack.languages].sort((a, b) => rank(a) - rank(b));
}

function packTitle(pack: PackInfo, uiLang: UiLang): string {
  return orderedPackLanguages(pack)
    .map((code) => {
      const l = LANG_BY_CODE.get(code);
      if (!l) return code;
      return uiLang === "fa" ? l.native : l.english;
    })
    .join(" + ");
}

/** Human description derived from pack composition (the manifest
 *  carries no description metadata). */
function packDescription(pack: PackInfo, uiLang: UiLang): string {
  const t = strings[uiLang];
  const codes = orderedPackLanguages(pack);
  const names = codes.map((code) => {
    const l = LANG_BY_CODE.get(code);
    return l ? (uiLang === "fa" ? l.native : l.english) : code;
  });
  if (pack.default) return t.packDescDefault;
  if (codes.length === 1 && codes[0] === "fa") return t.packDescPersianOnly;
  if (codes.length === 1) return t.packDescSingle.replace("{name}", names[0]);
  let desc = t.packDescMulti
    .replace("{n}", String(codes.length))
    .replace("{langs}", names.join(uiLang === "fa" ? "، " : ", "));
  if (codes.includes("en") && !codes.includes("fa")) desc += t.packDescWithEnglish;
  return desc;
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
  const [diag, setDiag] = useState<InsertionDiagnostics | null>(null);
  const [packQuery, setPackQuery] = useState("");
  const [downloadingPackId, setDownloadingPackId] = useState<string | null>(null);
  const committed = useRef("");
  const peakPct = useRef(0);
  const uiLangRef = useRef<UiLang>(uiLang);
  uiLangRef.current = uiLang;
  const noticeTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Transient notice (e.g. "Copied — press Ctrl+V"); auto-clears so a
  // stale message never claims a later dictation was only copied.
  const showNotice = useCallback((text: string | null, sticky = false) => {
    if (noticeTimer.current) clearTimeout(noticeTimer.current);
    noticeTimer.current = null;
    setNotice(text);
    if (text && !sticky) {
      noticeTimer.current = setTimeout(() => setNotice(null), 8000);
    }
  }, []);

  const packId = settings?.model_pack ?? "";
  const lang = settings?.dictation_language ?? "auto";
  const anyInstalled = packs.some((p) => p.installed);
  const firstRun = packs.length > 0 && !anyInstalled;

  const refresh = useCallback(async () => {
    try {
      const [st, pk, hist, m, d] = await Promise.all([
        invoke<Status>("get_status"),
        invoke<PackInfo[]>("list_packs"),
        invoke<HistoryEntry[]>("get_history"),
        invoke<string[]>("list_microphones").catch(() => [] as string[]),
        invoke<InsertionDiagnostics>("insertion_diagnostics").catch(() => null),
      ]);
      setStatus(st);
      setDictating(st.dictating);
      setPacks(pk);
      setHistory(hist);
      setMics(m);
      setDiag(d);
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
      listen<string>("dictation-warning", (e) => showNotice(e.payload, true)),
      listen<string>("settings-warning", (e) => showNotice(e.payload, true)),
      listen<InsertionResult>("insertion-result", (e) => {
        const s = strings[uiLangRef.current];
        if (e.payload.outcome === "copied-only") {
          // Never claim inserted when only copied (Wayland without
          // a paste-injection tool).
          showNotice(s.copiedPressPaste);
        } else if (e.payload.outcome === "failed") {
          showNotice(
            e.payload.detail
              ? `${s.insertFailed}: ${e.payload.detail}`
              : s.insertFailed,
            true,
          );
        } else {
          showNotice(null);
        }
      }),
    ];
    return () => {
      unlisteners.forEach((p) => p.then((f) => f()));
    };
  }, [refresh, loadSettings, showNotice]);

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

  // Download a specific pack without changing the selection; the row
  // then offers Select. Only one download runs at a time (Rust also
  // rejects duplicates).
  const downloadPack = async (id: string) => {
    if (downloadPct !== null) return; // no duplicate downloads
    setError(null);
    setDownloadFailed(false);
    peakPct.current = 0;
    setDownloadingPackId(id);
    setDownloadPct(0);
    try {
      await invoke("download_model", { packId: id });
      setDownloadPct(null);
      setDownloadingPackId(null);
      refresh();
    } catch (e) {
      setError(String(e));
      setDownloadFailed(true);
      setDownloadPct(null);
      setDownloadingPackId(null);
    }
  };

  const download = () => downloadPack(packId);

  const saveSettings = async () => {
    if (!settings) return;
    setError(null);
    showNotice(null);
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
      showNotice(t.settingsSaved);
      refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const patch = (p: Partial<SettingsDto>) =>
    setSettings((s) => (s ? { ...s, ...p } : s));

  const packLanguages = packs.find((p) => p.id === packId)?.languages ?? [];

  // Telegram-style pack rows: recommended default first, then
  // downloaded packs, then the rest by name. Search matches pack id,
  // language codes, English and native names.
  const visiblePacks = packs
    .filter((p) => {
      const q = packQuery.trim().toLowerCase();
      if (!q) return true;
      if (p.id.toLowerCase().includes(q)) return true;
      return p.languages.some((code) => {
        const l = LANG_BY_CODE.get(code);
        return (
          code.toLowerCase().includes(q) ||
          (l !== undefined &&
            (l.english.toLowerCase().includes(q) || l.native.includes(packQuery.trim())))
        );
      });
    })
    .sort((a, b) => {
      const rank = (p: PackInfo) => (p.default ? 0 : p.installed ? 1 : 2);
      return rank(a) - rank(b) || packTitle(a, "en").localeCompare(packTitle(b, "en"));
    });

  const sessionLabel = (session: string) =>
    session === "wayland"
      ? t.sessionWayland
      : session === "x11"
        ? t.sessionX11
        : session === "native"
          ? t.sessionNative
          : t.sessionUnknown;

  const methodLabel = (method: string) =>
    method === "enigo-type"
      ? t.methodEnigoType
      : method === "clipboard+wtype"
        ? t.methodClipboardWtype
        : method === "clipboard+ydotool"
          ? t.methodClipboardYdotool
          : method === "clipboard-only"
            ? t.methodClipboardOnly
            : t.methodUnavailable;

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
          <h2>{t.modelPack}</h2>
          <span className={dictating ? "badge live" : "badge"}>
            {dictating ? t.listening : t.ready}
          </span>
        </div>
        <input
          className="pack-search"
          value={packQuery}
          onChange={(e) => setPackQuery(e.target.value)}
          placeholder={t.packSearch}
          dir="auto"
          aria-label={t.packSearch}
        />
        <ul className="pack-list">
          {visiblePacks.map((p) => {
            const selected = p.id === packId;
            const downloadingThis = downloadingPackId === p.id && downloadPct !== null;
            return (
              <li key={p.id} className={selected ? "pack-row selected" : "pack-row"}>
                <div className="pack-main">
                  <div className="pack-title" dir="auto">
                    {packTitle(p, uiLang)}
                    {p.default && <span className="pack-tag">{t.packRecommended}</span>}
                  </div>
                  <div className="pack-langs">
                    {orderedPackLanguages(p).map((code) => {
                      const l = LANG_BY_CODE.get(code);
                      return (
                        <span
                          key={code}
                          className="pack-lang"
                          dir={l?.rtl ? "rtl" : "ltr"}
                          lang={code}
                        >
                          {l ? l.native : code}
                        </span>
                      );
                    })}
                  </div>
                  <p className="pack-desc">{packDescription(p, uiLang)}</p>
                  <div className="pack-meta">
                    {p.installed
                      ? `${t.packDownloaded} ✓`
                      : `${(p.total_bytes / 1e6).toFixed(0)} ${t.megabytes}`}
                  </div>
                  {downloadingThis && (
                    <div className="bar">
                      <div style={{ width: `${downloadPct}%` }} />
                    </div>
                  )}
                </div>
                <div className="pack-action">
                  {selected && p.installed ? (
                    <button disabled>{t.packSelected}</button>
                  ) : downloadingThis ? (
                    <>
                      <button disabled>
                        {t.downloading} {downloadPct}%
                      </button>
                      <button
                        className="ghost"
                        onClick={() => invoke("cancel_download").catch(() => {})}
                      >
                        {t.cancelDownload}
                      </button>
                    </>
                  ) : p.installed ? (
                    <button
                      disabled={dictating}
                      onClick={() => changeSelection(p.id, "auto")}
                    >
                      {t.packSelect}
                    </button>
                  ) : (
                    <button
                      disabled={downloadPct !== null}
                      onClick={() => downloadPack(p.id)}
                    >
                      {t.packDownload}
                    </button>
                  )}
                </div>
              </li>
            );
          })}
          {visiblePacks.length === 0 && <li className="hint">{t.packNoResults}</li>}
        </ul>
        <p className="hint">{t.packQualityNote}</p>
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
        </div>
        {dictating && <p className="hint">{t.selectionLocked}</p>}

        <button
          className={dictating ? "mic recording" : "mic"}
          onClick={toggle}
          disabled={!status?.model_installed}
          style={{ boxShadow: dictating ? `0 0 0 ${8 + level * 40}px rgba(66,221,244,.18)` : undefined }}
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
          {diag && (
            <p className="hint diag" dir="auto">
              {t.insertion}: {sessionLabel(diag.session)} ·{" "}
              {methodLabel(diag.method)}
              <br />
              <span dir="ltr">
                wl-copy {diag.wl_copy ? "✓" : "—"} · wtype {diag.wtype ? "✓" : "—"} ·
                ydotool {diag.ydotool ? "✓" : "—"} · enigo {diag.enigo ? "✓" : "—"}
              </span>
            </p>
          )}
          {diag?.session === "wayland" && (
            <p className="hint">{t.waylandInsertionHint}</p>
          )}
          <p className="hint">{t.overlayHint}</p>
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

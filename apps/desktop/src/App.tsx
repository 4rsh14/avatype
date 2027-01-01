// AvaType desktop shell (0.4.0 redesign).
//
// Views: Studio / Media / History / Models / Dictionary / Settings,
// plus a skippable first-run onboarding and the floating Mini Studio
// route (?window=mini, see MiniStudio.tsx). All backend contracts
// are the pre-existing Tauri commands/events — recording, live
// partial/commit/final text, mic-level, model download progress,
// insertion-result, Media Studio and MCP are preserved as-is.
//
// Interface language (fa/en/ar, auto-detected with a persisted
// override) is separate from the spoken/dictation language.
// Demo mode (?demo=…, see demo.ts) renders these same screens with
// labelled sample data and invokes no backend command.
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  DEMO_HISTORY,
  DEMO_LEVELS,
  DEMO_PACKS,
  DEMO_SETTINGS,
  DEMO_STATUS,
  DEMO_TRANSCRIPT,
  demoParams,
} from "./demo";
import {
  applyDocumentLang,
  fill,
  isUiLang,
  resolveUiLang,
  strings,
  type Strings,
  type UiLang,
  type UiLangPref,
} from "./i18n";
import { DICTATION_LANGUAGES } from "./languages";
import { McpSettings, MediaStudio } from "./MediaStudio";
import MiniStudio from "./MiniStudio";
import {
  LANG_BY_CODE,
  formatPackSize,
  orderedPackLanguages,
  packDescription,
  packTitle,
  recommendedPack,
  resolvePackForLanguage,
  resolveSelectionPack,
} from "./packs";
import { loadPrefs, savePrefs, type Prefs, type UpdateCheckPref } from "./prefs";
import {
  installPluginUpdate,
  launchCheckDue,
  openProjectPage,
  relaunchApp,
  runUpdateCheck,
  type UpdateOffer,
} from "./updater";
import { applyThemePref, type ThemePrefShape } from "./theme";
import { ThemeSettings } from "./ThemeSettings";
import type {
  DictationPhase,
  HistoryEntry,
  InsertionDiagnostics,
  InsertionResult,
  PackInfo,
  ProgressPayload,
  SettingsDto,
  TranslationStatus,
  Status,
} from "./types";

type View = "studio" | "media" | "history" | "models" | "dictionary" | "settings";
const VIEWS: View[] = ["studio", "media", "history", "models", "dictionary", "settings"];
const BAR_COUNT = 48;

function formatElapsed(ms: number): string {
  const total = Math.floor(ms / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}

/** Voiceprint bars: heights come from real mic-level events while
 *  recording. Idle bars sit flat — no invented waveform. */
function Waveform({ levels, phase, label }: { levels: number[]; phase: DictationPhase; label: string }) {
  return (
    <div className={`waveform phase-${phase}`} role="img" aria-label={label}>
      {levels.map((v, i) => (
        <span
          key={i}
          style={{ height: `${phase === "recording" || phase === "completed" ? 5 + Math.round(Math.min(1, v) * 52) : 5}px` }}
        />
      ))}
    </div>
  );
}

function VoiceprintMark() {
  return (
    <span className="voiceprint" aria-hidden="true">
      <i /><i /><i /><i /><i />
    </span>
  );
}

export default function App() {
  if (new URLSearchParams(window.location.search).get("window") === "mini") {
    return <MiniStudio />;
  }
  return <MainApp />;
}

function MainApp() {
  const demo = demoParams();
  const [prefs, setPrefsState] = useState<Prefs>(() => loadPrefs().prefs);
  const prefsExisted = useRef(loadPrefs().existed);
  // Demo theme/accent params are screenshot starting points only:
  // the first appearance change in demo mode seeds prefs from them
  // and then follows the user's clicks like the real app.
  const [demoThemeActive, setDemoThemeActive] = useState(true);
  const setPrefs = useCallback((patch: Partial<Prefs>) => {
    const touchesTheme =
      "theme" in patch || "accentDark" in patch ||
      "accentLight" in patch || "customTheme" in patch;
    if (demo && touchesTheme) {
      setDemoThemeActive(false);
      patch = {
        ...(demo.theme && !("theme" in patch) ? { theme: demo.theme } : {}),
        ...(demo.accent && !("accentDark" in patch)
          ? { accentDark: { kind: "curated", id: demo.accent } as const }
          : {}),
        ...(demo.accent && !("accentLight" in patch)
          ? { accentLight: { kind: "curated", id: demo.accent } as const }
          : {}),
        ...patch,
      };
    }
    setPrefsState((prev) => {
      const next = { ...prev, ...patch };
      if (!demo) savePrefs(next);
      return next;
    });
  }, [demo]);

  const uiLang: UiLang = demo?.lang ?? resolveUiLang(prefs.uiLang);
  const t: Strings = strings[uiLang];
  const uiLangRef = useRef(uiLang);
  uiLangRef.current = uiLang;

  const initialView: View =
    demo && VIEWS.includes(demo.view as View) ? (demo.view as View) : "studio";
  const [view, setView] = useState<View>(initialView);
  const [settings, setSettings] = useState<SettingsDto | null>(demo ? DEMO_SETTINGS : null);
  const [status, setStatus] = useState<Status | null>(demo ? DEMO_STATUS : null);
  const [packs, setPacks] = useState<PackInfo[]>(demo ? DEMO_PACKS : []);
  const [packsLoaded, setPacksLoaded] = useState(Boolean(demo));
  const [history, setHistory] = useState<HistoryEntry[]>(demo ? DEMO_HISTORY : []);
  const [mics, setMics] = useState<string[]>(demo ? ["USB Microphone"] : []);
  const [diag, setDiag] = useState<InsertionDiagnostics | null>(
    demo ? { session: "wayland", wl_copy: true, wtype: true, ydotool: false, enigo: false, method: "clipboard+wtype" } : null,
  );
  const [phase, setPhase] = useState<DictationPhase>(
    demo?.state === "recording" || demo?.state === "transcribing" ||
      demo?.state === "completed" || demo?.state === "error"
      ? demo.state
      : "idle",
  );
  const [dictating, setDictating] = useState(demo?.state === "recording");
  const [liveText, setLiveText] = useState(
    demo && (demo.state === "recording" || demo.state === "transcribing")
      ? DEMO_TRANSCRIPT[demo.lang ?? "fa"]
      : "",
  );
  const [finalText, setFinalText] = useState(
    demo && demo.state === "completed" ? DEMO_TRANSCRIPT[demo.lang ?? "fa"] : "",
  );
  const [levels, setLevels] = useState<number[]>(
    demo?.state === "recording" || demo?.state === "completed"
      ? DEMO_LEVELS
      : Array(BAR_COUNT).fill(0),
  );
  const [elapsed, setElapsed] = useState(0);
  const [insertion, setInsertion] = useState<InsertionResult | null>(
    demo?.state === "completed" ? { outcome: "inserted", detail: null } : null,
  );
  const [downloadPct, setDownloadPct] = useState<number | null>(null);
  const [downloadFailed, setDownloadFailed] = useState(false);
  const [downloadingPackId, setDownloadingPackId] = useState<string | null>(null);
  const [pendingDownload, setPendingDownload] = useState<PackInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [dictRows, setDictRows] = useState<[string, string][]>(
    demo ? DEMO_SETTINGS.dictionary : [],
  );
  const [packQuery, setPackQuery] = useState("");
  const [translationStatus, setTranslationStatus] = useState<TranslationStatus | null>(null);
  const [translationBusy, setTranslationBusy] = useState(false);
  const [appVersion, setAppVersion] = useState<string>(demo ? "0.4.0" : "…");
  const [updateResult, setUpdateResult] = useState<string | null>(null);
  const [updateChecking, setUpdateChecking] = useState(false);
  // In-app updater banner state (0.5.6): an offer waiting for the
  // user's decision, download progress, then a relaunch prompt.
  const [updateOffer, setUpdateOffer] = useState<UpdateOffer | null>(null);
  const [updatePhase, setUpdatePhase] = useState<
    "idle" | "downloading" | "installed" | "failed"
  >("idle");
  const [updatePct, setUpdatePct] = useState<number | null>(null);
  const [updateInstallError, setUpdateInstallError] = useState<string | null>(null);
  const launchUpdateCheckStarted = useRef(false);
  const [confirmClear, setConfirmClear] = useState(false);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);
  const [obDone, setObDone] = useState(false);

  const committed = useRef("");
  const peakPct = useRef(0);
  const startedAt = useRef<number | null>(
    demo?.state === "recording" ? Date.now() - 42_000 : null,
  );
  const stopRequested = useRef(false);
  const noticeTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const savedSnapshot = useRef<string>(demo ? JSON.stringify(DEMO_SETTINGS) : "");
  const syncedLangFor = useRef<string | null>(null);
  const migrated = useRef(false);

  const packId = settings?.model_pack ?? "";
  const lang = settings?.dictation_language ?? "auto";
  const anyInstalled = packs.some((p) => p.installed);
  const selectedPack = packs.find((p) => p.id === packId) ?? null;
  // Effective pack: when the selected pack is not installed but the
  // dictation language is covered by another installed pack (e.g.
  // en-es-it-pt installed, English selected via en-fa), that pack
  // serves dictation — no download is offered for the language.
  const activePack = resolveSelectionPack(packs, packId, lang) ?? selectedPack;
  const showOnboarding =
    (demo?.view === "onboarding" && !obDone) ||
    (!demo && packsLoaded && settings !== null && !prefs.onboarded &&
      (prefsExisted.current || !anyInstalled));

  const showNotice = useCallback((text: string | null, sticky = false) => {
    if (noticeTimer.current) clearTimeout(noticeTimer.current);
    noticeTimer.current = null;
    setNotice(text);
    if (text && !sticky) {
      noticeTimer.current = setTimeout(() => setNotice(null), 8000);
    }
  }, []);

  // Theme + document language/direction. Demo mode overrides the
  // stored theme/accent for screenshots without persisting them.
  const demoOverride = demo && demoThemeActive ? demo : null;
  const effectiveThemePref: ThemePrefShape = {
    theme: demoOverride?.theme ?? prefs.theme,
    accentDark: demoOverride?.accent
      ? { kind: "curated", id: demoOverride.accent }
      : prefs.accentDark,
    accentLight: demoOverride?.accent
      ? { kind: "curated", id: demoOverride.accent }
      : prefs.accentLight,
    customTheme: prefs.customTheme,
  };
  useEffect(() => {
    applyThemePref(effectiveThemePref);
    if (effectiveThemePref.theme !== "system") return;
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const onChange = () => applyThemePref(effectiveThemePref);
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [
    effectiveThemePref.theme,
    effectiveThemePref.accentDark,
    effectiveThemePref.accentLight,
    effectiveThemePref.customTheme,
  ]);
  useEffect(() => applyDocumentLang(uiLang), [uiLang]);

  const refresh = useCallback(async () => {
    if (demo) return;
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
      setPacksLoaded(true);
      setHistory(hist);
      setMics(m);
      setDiag(d);
    } catch (e) {
      setError(String(e));
      setPacksLoaded(true);
    }
  }, [demo]);

  const loadTranslationStatus = useCallback(async () => {
    if (demo) return;
    try {
      setTranslationStatus(await invoke<TranslationStatus>("get_translation_status"));
    } catch {
      setTranslationStatus(null);
    }
  }, [demo]);

  const downloadTranslation = useCallback(
    async (source: string, target: string, engine: string) => {
      setTranslationBusy(true);
      setError(null);
      try {
        await invoke("download_translation", { source, target, engine });
        await loadTranslationStatus();
      } catch (e) {
        setError(String(e));
      } finally {
        setTranslationBusy(false);
      }
    },
    [loadTranslationStatus],
  );

  const deleteTranslation = useCallback(
    async (source: string, target: string, engine: string) => {
      setTranslationBusy(true);
      try {
        await invoke("delete_translation", { source, target, engine });
        await loadTranslationStatus();
      } catch (e) {
        setError(String(e));
      } finally {
        setTranslationBusy(false);
      }
    },
    [loadTranslationStatus],
  );

  const deleteTranslationLanguage = useCallback(
    async (language: string) => {
      setTranslationBusy(true);
      try {
        await invoke("delete_translation_language", { language });
        await loadTranslationStatus();
      } catch (e) {
        setError(String(e));
      } finally {
        setTranslationBusy(false);
      }
    },
    [loadTranslationStatus],
  );

  const loadSettings = useCallback(async () => {
    if (demo) return;
    try {
      const s = await invoke<SettingsDto>("get_settings");
      setSettings(s);
      setDictRows(s.dictionary);
      savedSnapshot.current = JSON.stringify(s);
    } catch (e) {
      setError(String(e));
    }
  }, [demo]);

  // Returning-user migration + backend ui_language sync (so the
  // overlay pill and tray speak the interface language too).
  useEffect(() => {
    if (demo || !settings || !packsLoaded) return;
    if (!prefsExisted.current && !migrated.current && anyInstalled) {
      // Existing install from before 0.4.0: keep their stored
      // interface language as the explicit override and never
      // force onboarding on them.
      migrated.current = true;
      setPrefs({
        onboarded: true,
        uiLang: isUiLang(settings.ui_language) ? settings.ui_language : "auto",
      });
      return;
    }
    if (settings.ui_language !== uiLang && syncedLangFor.current !== uiLang) {
      syncedLangFor.current = uiLang;
      const next = { ...settings, ui_language: uiLang };
      invoke<SettingsDto>("save_settings", { settings: next })
        .then((s) => {
          setSettings(s);
          savedSnapshot.current = JSON.stringify(s);
        })
        .catch((e) => setError(String(e)));
    }
  }, [demo, settings, packsLoaded, anyInstalled, uiLang, setPrefs]);

  useEffect(() => {
    if (demo) return;
    loadSettings();
    loadTranslationStatus();
    refresh();
    invoke<string>("app_version").then(setAppVersion).catch(() => setAppVersion("—"));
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
          if (e.payload.kind === "final") {
            setFinalText(e.payload.text);
            setPhase("completed");
          } else {
            setPhase("idle");
          }
          setLiveText("");
          committed.current = "";
          stopRequested.current = false;
          setDictating(false);
          refresh();
        }
      }),
      listen<boolean>("dictation-state", (e) => {
        setDictating(e.payload);
        if (e.payload) {
          if (!startedAt.current) startedAt.current = Date.now();
          setPhase(stopRequested.current ? "transcribing" : "recording");
        }
      }),
      listen<number>("mic-level", (e) => {
        setLevels((prev) => [...prev.slice(1), Math.min(1, Math.max(0, e.payload))]);
      }),
      listen<{ state: string }>("overlay-state", (e) => {
        // Hotkey/tray stop: mirror the backend's transcribing phase.
        if (e.payload.state === "transcribing") {
          stopRequested.current = true;
          setPhase("transcribing");
        }
      }),
      listen<ProgressPayload>("model-progress", (e) => {
        const pct = Math.max(0, Math.min(100, e.payload.percent));
        peakPct.current = Math.max(peakPct.current, pct);
        setDownloadPct(peakPct.current);
      }),
      listen<string>("dictation-error", (e) => {
        setError(e.payload);
        setPhase("error");
        stopRequested.current = false;
        setDictating(false);
      }),
      listen<string>("dictation-warning", (e) => showNotice(e.payload, true)),
      listen<string>("settings-warning", (e) => showNotice(e.payload, true)),
      listen<InsertionResult>("insertion-result", (e) => {
        setInsertion(e.payload);
        const s = strings[uiLangRef.current];
        if (e.payload.outcome === "copied-only") {
          showNotice(s.copiedPressPaste);
        } else if (e.payload.outcome === "failed") {
          showNotice(
            e.payload.detail ? `${s.insertFailed}: ${e.payload.detail}` : s.insertFailed,
            true,
          );
        } else {
          showNotice(null);
        }
      }),
      listen<boolean>("mini-visibility", (e) => setPrefs({ miniEnabled: e.payload })),
      listen<boolean>("mini-pin", (e) => setPrefs({ miniPinned: e.payload })),
    ];
    return () => {
      unlisteners.forEach((p) => p.then((f) => f()));
    };
  }, [demo, refresh, loadSettings, showNotice, setPrefs]);

  // Launch update check (0.5.6): opt-out (Settings -> Updates),
  // throttled to once per 6 h via the persisted timestamp, silent
  // on failure/offline, and never blocking dictation. An offer
  // shows the non-blocking banner unless the user skipped that
  // exact version. Nothing downloads or installs here.
  useEffect(() => {
    if (demo || launchUpdateCheckStarted.current) return;
    launchUpdateCheckStarted.current = true;
    const initial = loadPrefs().prefs;
    if (initial.updateCheck !== "auto") return;
    if (!launchCheckDue(initial.lastUpdateCheckAt)) return;
    setPrefs({ lastUpdateCheckAt: Date.now() });
    runUpdateCheck(initial.updateMetadataUrl)
      .then((outcome) => {
        if (
          outcome.offer &&
          outcome.offer.version !== initial.skippedUpdateVersion
        ) {
          setUpdateOffer(outcome.offer);
          setUpdatePhase("idle");
        }
      })
      .catch(() => {
        // Offline / metadata unreachable: silent by design.
      });
  }, [demo, setPrefs]);

  // Recording duration (frontend clock from dictation start; the
  // backend overlay keeps its own elapsed for the pill/mini).
  useEffect(() => {
    if (phase !== "recording" && phase !== "transcribing") return;
    const tick = () => {
      if (startedAt.current) setElapsed(Date.now() - startedAt.current);
    };
    tick();
    const id = window.setInterval(tick, 250);
    return () => window.clearInterval(id);
  }, [phase]);

  const changeSelection = async (nextPack: string, nextLang: string) => {
    // Language-first resolution: an explicit language already
    // covered by an installed pack reuses that pack instead of
    // selecting (and offering to download) a non-installed one.
    let resolvedPack = nextPack;
    if (nextLang !== "auto") {
      const covering = resolvePackForLanguage(packs, nextLang, nextPack);
      if (covering?.installed) resolvedPack = covering.id;
    }
    if (demo) {
      setSettings((s) =>
        s ? { ...s, model_pack: resolvedPack, dictation_language: nextLang } : s,
      );
      return;
    }
    setError(null);
    try {
      const s = await invoke<SettingsDto>("set_selection", {
        packId: resolvedPack,
        lang: nextLang,
      });
      setSettings(s);
      savedSnapshot.current = JSON.stringify(s);
      refresh();
    } catch (e) {
      setError(String(e));
      loadSettings();
    }
  };

  // Deletion/stale-selection sync: if the persisted pack is gone
  // but an installed pack covers the dictation language, persist
  // the resolved selection once (backend normalize does the same
  // at startup; this covers packs removed while running).
  const syncedSelectionFor = useRef<string | null>(null);
  useEffect(() => {
    if (demo || !packsLoaded || !settings || dictating) return;
    if (!activePack?.installed || activePack.id === packId) return;
    const key = `${packId}->${activePack.id}:${lang}`;
    if (syncedSelectionFor.current === key) return;
    syncedSelectionFor.current = key;
    changeSelection(activePack.id, lang);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [demo, packsLoaded, settings, dictating, activePack, packId, lang]);

  const toggle = async () => {
    setError(null);
    if (demo) {
      if (phase === "recording") {
        setPhase("completed");
        setDictating(false);
        setFinalText(DEMO_TRANSCRIPT[uiLang]);
        setLiveText("");
        setInsertion({ outcome: "inserted", detail: null });
      } else {
        setPhase("recording");
        setDictating(true);
        startedAt.current = Date.now();
        setLevels(DEMO_LEVELS);
        setLiveText(DEMO_TRANSCRIPT[uiLang]);
        setFinalText("");
        setInsertion(null);
      }
      return;
    }
    try {
      if (dictating) {
        stopRequested.current = true;
        setPhase("transcribing");
        await invoke("stop_dictation");
      } else {
        committed.current = "";
        setLiveText("");
        setFinalText("");
        setInsertion(null);
        setLevels(Array(BAR_COUNT).fill(0));
        startedAt.current = Date.now();
        setElapsed(0);
        await invoke("start_dictation", {});
        setDictating(true);
        setPhase("recording");
      }
    } catch (e) {
      setError(String(e));
      setPhase("error");
    }
  };

  const cancelDictation = () => {
    if (demo) {
      setPhase("idle");
      setDictating(false);
      setLiveText("");
      return;
    }
    invoke("cancel_dictation").catch((e) => setError(String(e)));
  };

  const downloadPack = async (id: string) => {
    setPendingDownload(null);
    if (demo) {
      showNotice(t.demoNote);
      return;
    }
    if (downloadPct !== null) return;
    // Never re-download an installed pack; its languages are
    // already available (explicit model-list downloads only ever
    // target non-installed packs).
    if (packs.find((p) => p.id === id)?.installed) {
      refresh();
      return;
    }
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

  const patch = (p: Partial<SettingsDto>) =>
    setSettings((s) => (s ? { ...s, ...p } : s));

  const saveSettings = async () => {
    if (!settings) return;
    if (demo) {
      showNotice(t.demoNote);
      return;
    }
    setError(null);
    const dictionary = dictRows
      .map(([a, b]) => [a.trim(), b.trim()] as [string, string])
      .filter(([a]) => a.length > 0);
    try {
      const s = await invoke<SettingsDto>("save_settings", {
        settings: { ...settings, dictionary },
      });
      setSettings(s);
      setDictRows(s.dictionary);
      savedSnapshot.current = JSON.stringify(s);
      showNotice(t.settingsSaved);
      refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const dirty =
    settings !== null &&
    JSON.stringify({ ...settings, dictionary: dictRows }) !== savedSnapshot.current;

  const copyText = async (text: string, key: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopiedKey(key);
      window.setTimeout(() => setCopiedKey(null), 2000);
    } catch {
      setError(t.copyFailed);
    }
  };

  const setMini = async (enabled: boolean, pinned: boolean) => {
    setPrefs({ miniEnabled: enabled, miniPinned: pinned });
    if (demo) return;
    try {
      await invoke("set_mini_window", { enabled, pinned });
    } catch (e) {
      setError(String(e));
    }
  };

  // Manual update check (Settings -> Check now), unified with the
  // launch check: plugin path where this install supports
  // in-place update, version.json guidance otherwise (see
  // updater.ts). Manual checks ignore the 6 h throttle and a
  // skipped version, and always report an honest result.
  const checkForUpdates = async () => {
    if (demo) {
      setUpdateResult(t.updateNotConfigured);
      return;
    }
    setUpdateChecking(true);
    setUpdateResult(t.updateChecking);
    try {
      const outcome = await runUpdateCheck(prefs.updateMetadataUrl);
      if (outcome.offer) {
        setUpdateOffer(outcome.offer);
        setUpdatePhase("idle");
        setUpdateResult(
          fill(t.updateAvailable, { version: outcome.offer.version }),
        );
      } else if (outcome.pluginUpToDate) {
        setUpdateResult(fill(t.updateUpToDate, { version: appVersion }));
      } else if (outcome.versionJson) {
        const r = outcome.versionJson;
        const version = r.latest_version ?? appVersion;
        let text =
          r.status === "not_configured"
            ? t.updateNotConfigured
            : r.status === "up_to_date"
              ? fill(t.updateUpToDate, { version })
              : r.status === "update_available"
                ? fill(t.updateAvailable, { version })
                : r.status === "rollback_available"
                  ? fill(t.updateRollback, { version })
                  : r.status === "not_offered"
                    ? fill(t.updateNotOffered, { version })
                    : r.status === "no_matching_release"
                      ? t.updateNoMatch
                      : fill(t.updateError, { detail: r.message });
        if (r.signature_status === "unverified_no_signature")
          text += ` ${t.updateSigNone}`;
        else if (r.signature_status === "unverified_no_key")
          text += ` ${t.updateSigUnverified}`;
        if (r.notes) text += `\n${r.notes}`;
        setUpdateResult(text);
      } else {
        setUpdateResult(
          fill(t.updateError, { detail: outcome.error ?? "unknown" }),
        );
      }
    } catch (e) {
      setUpdateResult(fill(t.updateError, { detail: String(e) }));
    } finally {
      setUpdateChecking(false);
    }
  };

  const dismissUpdateOffer = () => {
    setUpdateOffer(null);
    setUpdatePhase("idle");
    setUpdateInstallError(null);
  };

  const skipUpdateOffer = () => {
    if (updateOffer) setPrefs({ skippedUpdateVersion: updateOffer.version });
    dismissUpdateOffer();
  };

  // Download + install the offered plugin update. The plugin
  // verifies the minisign signature before installing; failure
  // leaves the current install untouched and is reported.
  // Windows exits/restarts itself inside the installer; macOS
  // and Linux land on the relaunch prompt below.
  const installOfferedUpdate = async () => {
    if (!updateOffer || updateOffer.kind !== "plugin") return;
    setUpdatePhase("downloading");
    setUpdatePct(null);
    setUpdateInstallError(null);
    try {
      await installPluginUpdate(updateOffer.update, setUpdatePct);
      setUpdatePhase("installed");
    } catch (e) {
      setUpdatePhase("failed");
      setUpdateInstallError(String(e));
    }
  };

  const packLanguages = activePack?.languages ?? [];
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
    session === "wayland" ? t.sessionWayland
    : session === "x11" ? t.sessionX11
    : session === "native" ? t.sessionNative
    : t.sessionUnknown;
  const methodLabel = (method: string) =>
    method === "enigo-type" ? t.methodEnigoType
    : method === "clipboard+wtype" ? t.methodClipboardWtype
    : method === "clipboard+ydotool" ? t.methodClipboardYdotool
    : method === "clipboard-only" ? t.methodClipboardOnly
    : t.methodUnavailable;

  const phaseLabel =
    phase === "recording" ? t.stateRecording
    : phase === "transcribing" ? t.stateTranscribing
    : phase === "completed" ? t.stateCompleted
    : phase === "error" ? t.stateError
    : t.stateIdle;

  const insertionLabel = !insertion
    ? t.insertionNone
    : insertion.outcome === "inserted" ? t.insertionInserted
    : insertion.outcome === "pasted" ? t.insertionPasted
    : insertion.outcome === "copied-only" ? t.insertionCopiedOnly
    : insertion.detail
      ? `${t.insertionFailedLabel}: ${insertion.detail}`
      : t.insertionFailedLabel;

  const navItems: [View, string][] = [
    ["studio", t.navStudio],
    ["media", t.navMedia],
    ["history", t.navHistory],
    ["models", t.navModels],
    ["dictionary", t.navDictionary],
    ["settings", t.navSettings],
  ];

  const downloadProgress = downloadPct !== null && (
    <div className="download-progress">
      <div
        className="bar"
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={downloadPct}
        aria-label={t.downloading}
      >
        <div style={{ width: `${downloadPct}%` }} />
      </div>
      <span dir="ltr">{downloadPct}%</span>
      <button
        type="button"
        className="btn ghost small"
        onClick={() => !demo && invoke("cancel_download").catch(() => {})}
      >
        {t.cancelDownload}
      </button>
    </div>
  );

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <VoiceprintMark />
          <div>
            <h1>{t.appName}</h1>
            <p>{t.tagline}</p>
          </div>
          {demo && <span className="demo-badge">{t.demoBadge}</span>}
        </div>
        <nav aria-label={t.navLabel}>
          {navItems.map(([v, label]) => (
            <button
              key={v}
              type="button"
              className={view === v && !showOnboarding ? "nav-item active" : "nav-item"}
              aria-current={view === v && !showOnboarding ? "page" : undefined}
              onClick={() => setView(v)}
            >
              <span className="nav-bars" aria-hidden="true"><i /><i /><i /></span>
              {label}
            </button>
          ))}
        </nav>
        <footer className="sidebar-foot">{t.privacy}</footer>
      </aside>

      <main className="content">
        {demo && (
          <p className="demo-banner" role="note">
            <strong>{t.demoBadge}</strong> — {t.demoNote}
          </p>
        )}
        {error && (
          <div className="banner error-banner" role="alert">
            <span dir="auto">{error}</span>
            <button type="button" className="btn ghost small" onClick={() => setError(null)}>
              {t.dismiss}
            </button>
          </div>
        )}
        {notice && (
          <p className="banner notice-banner" role="status" dir="auto">{notice}</p>
        )}
        {updateOffer && (
          <div className="banner update-banner" role="status">
            <div className="update-banner-body">
              <strong>
                {fill(t.updateBannerTitle, { version: updateOffer.version })}
              </strong>
              {updateOffer.notes && (
                <span className="update-notes" dir="auto">
                  {updateOffer.notes.slice(0, 600)}
                </span>
              )}
              {updatePhase === "installed" ? (
                <span>{t.updateRestartPrompt}</span>
              ) : updatePhase === "failed" ? (
                <span dir="auto">
                  {fill(t.updateInstallFailed, {
                    detail: updateInstallError ?? "",
                  })}
                </span>
              ) : updateOffer.kind === "plugin" ? (
                <span className="hint">{t.updateSignatureNote}</span>
              ) : (
                <>
                  <span className="hint">{t.updateGuidance}</span>
                  {updateOffer.artifactSha256 && (
                    <span className="hint" dir="ltr">
                      {fill(t.updateSha256, { sha: updateOffer.artifactSha256 })}
                    </span>
                  )}
                </>
              )}
              {updatePhase === "downloading" && (
                <div className="download-progress">
                  <div
                    className={`bar${updatePct === null ? " indeterminate" : ""}`}
                    role="progressbar"
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-valuenow={updatePct ?? undefined}
                    aria-label={t.updateDownloading}
                  >
                    <div
                      style={
                        updatePct === null
                          ? undefined
                          : { width: `${updatePct}%` }
                      }
                    />
                  </div>
                  <span>{t.updateDownloading}</span>
                  {updatePct !== null && <span dir="ltr">{updatePct}%</span>}
                </div>
              )}
            </div>
            <div className="update-banner-actions">
              {updatePhase === "installed" ? (
                <>
                  <button
                    type="button"
                    className="btn small"
                    onClick={() => void relaunchApp().catch(() => {})}
                  >
                    {t.updateRestartNow}
                  </button>
                  <button
                    type="button"
                    className="btn ghost small"
                    onClick={dismissUpdateOffer}
                  >
                    {t.updateLater}
                  </button>
                </>
              ) : updatePhase === "downloading" ? null : (
                <>
                  {updateOffer.kind === "plugin" ? (
                    <button
                      type="button"
                      className="btn small"
                      onClick={() => void installOfferedUpdate()}
                    >
                      {t.updateInstall}
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="btn small"
                      onClick={() =>
                        void openProjectPage().catch((e) =>
                          setError(String(e)),
                        )
                      }
                    >
                      {t.updateOpenProjectPage}
                    </button>
                  )}
                  <button
                    type="button"
                    className="btn ghost small"
                    onClick={dismissUpdateOffer}
                  >
                    {t.updateLater}
                  </button>
                  <button
                    type="button"
                    className="btn ghost small"
                    onClick={skipUpdateOffer}
                  >
                    {t.updateSkipVersion}
                  </button>
                </>
              )}
            </div>
          </div>
        )}

        {!demo && (!settings || !packsLoaded) && !error ? (
          <p className="empty-state" role="status">{t.loading}</p>
        ) : showOnboarding ? (
          <Onboarding
            t={t}
            uiLang={uiLang}
            uiLangPref={prefs.uiLang}
            packs={packs}
            downloadPct={downloadPct}
            downloadingPackId={downloadingPackId}
            onUiLang={(pref) => setPrefs({ uiLang: pref })}
            onDownload={(pack) => {
              if (!pack.installed) setPendingDownload(pack);
            }}
            onFinish={(pack, spokenLang) => {
              setObDone(true);
              setPrefs({ onboarded: true });
              if (pack) changeSelection(pack.id, spokenLang);
              setView("studio");
            }}
            onSkip={() => {
              setObDone(true);
              setPrefs({ onboarded: true });
              setView("studio");
            }}
          />
        ) : view === "studio" ? (
          <section aria-labelledby="studio-title">
            <div className="view-head">
              <h2 id="studio-title">{t.studioTitle}</h2>
              <span className={`phase-chip ${phase}`} role="status">
                <span className={`phase-dot ${phase}`} aria-hidden="true" />
                {phaseLabel}
                {(phase === "recording" || phase === "transcribing") && (
                  <span dir="ltr" aria-label={t.duration}>{formatElapsed(elapsed)}</span>
                )}
              </span>
            </div>

            {status && !status.model_installed && !activePack?.installed && (
              <div className="banner warn-banner">
                <span>{t.noModelInstalled}</span>
                <button type="button" className="btn small" onClick={() => setView("models")}>
                  {t.goToModels}
                </button>
              </div>
            )}

            <div className="studio-grid">
              <div className="panel studio-main">
                <Waveform levels={levels} phase={phase} label={t.waveformLabel} />
                <div className="transcript-lines" aria-hidden="true"><i /><i /><i /></div>
                <div
                  className="transcript"
                  dir="auto"
                  aria-label={phase === "recording" ? t.liveTranscript : t.transcriptLabel}
                  aria-live="polite"
                >
                  {liveText || finalText || <span className="transcript-empty">{t.transcriptEmpty}</span>}
                </div>
                <div className="studio-controls">
                  <button
                    type="button"
                    className={phase === "recording" ? "btn record big recording" : "btn record big"}
                    onClick={toggle}
                    disabled={
                      phase === "transcribing" ||
                      (!demo && !status?.model_installed && !activePack?.installed)
                    }
                    aria-keyshortcuts={settings?.hotkey}
                  >
                    <span className="record-dot" aria-hidden="true" />
                    {phase === "recording" ? t.stop : phase === "transcribing" ? t.stateTranscribing : t.start}
                  </button>
                  {phase === "recording" && (
                    <button type="button" className="btn ghost" onClick={cancelDictation}>
                      {t.cancel}
                    </button>
                  )}
                  <button
                    type="button"
                    className="btn ghost"
                    disabled={!(liveText || finalText)}
                    onClick={() => copyText(liveText || finalText, "studio")}
                  >
                    {copiedKey === "studio" ? t.copied : t.copy}
                  </button>
                  <button
                    type="button"
                    className="btn ghost"
                    disabled={!(liveText || finalText) || phase === "recording"}
                    onClick={() => {
                      setLiveText("");
                      setFinalText("");
                      setPhase("idle");
                      setInsertion(null);
                    }}
                  >
                    {t.clearText}
                  </button>
                </div>
                <p className="hint">{t.hotkeyHint}</p>
              </div>

              <div className="studio-side">
                <div className="panel">
                  <label className="field">
                    {t.spokenLanguage}
                    <select
                      value={lang}
                      disabled={dictating}
                      onChange={(e) => changeSelection(activePack?.id ?? packId, e.target.value)}
                    >
                      <option value="auto">{t.auto}</option>
                      {DICTATION_LANGUAGES.filter((l) => packLanguages.includes(l.code)).map((l) => (
                        <option key={l.code} value={l.code}>
                          {l.native} ({l.english})
                        </option>
                      ))}
                    </select>
                  </label>
                  <p className="hint">{t.spokenLanguageHint}</p>
                  {dictating && <p className="hint">{t.selectionLocked}</p>}
                </div>
                <div className="panel">
                  <h3>{t.activeModel}</h3>
                  <p className="model-name" dir="auto">
                    {activePack ? packTitle(activePack, uiLang) : "—"}
                    {activePack && !activePack.installed && (
                      <span className="pack-tag warn">{t.packNotInstalled}</span>
                    )}
                  </p>
                  <button type="button" className="btn ghost small" onClick={() => setView("models")}>
                    {t.changeModel}
                  </button>
                </div>
                <div className="panel">
                  <h3>{t.insertion}</h3>
                  <p className="hint" dir="auto">{insertionLabel}</p>
                  {diag && (
                    <p className="hint" dir="auto">
                      {sessionLabel(diag.session)} · {methodLabel(diag.method)}
                    </p>
                  )}
                </div>
              </div>
            </div>
          </section>
        ) : view === "media" ? (
          <MediaStudio uiLang={uiLang} packs={packs} currentPackId={activePack?.id ?? packId} demo={Boolean(demo)} />
        ) : view === "history" ? (
          <section aria-labelledby="history-title">
            <div className="view-head">
              <h2 id="history-title">{t.history}</h2>
              {history.length > 0 && !confirmClear && (
                <button type="button" className="btn ghost small" onClick={() => setConfirmClear(true)}>
                  {t.clearHistory}
                </button>
              )}
            </div>
            {confirmClear && (
              <div className="banner warn-banner" role="alertdialog" aria-label={t.clearHistory}>
                <span>{t.clearHistoryConfirm}</span>
                <button
                  type="button"
                  className="btn small danger"
                  onClick={async () => {
                    setConfirmClear(false);
                    if (demo) { setHistory([]); return; }
                    await invoke("clear_history").catch((e) => setError(String(e)));
                    refresh();
                  }}
                >
                  {t.confirmClear}
                </button>
                <button type="button" className="btn ghost small" onClick={() => setConfirmClear(false)}>
                  {t.cancel}
                </button>
              </div>
            )}
            {settings && !settings.keep_history ? (
              <p className="empty-state">{t.historyOff}</p>
            ) : history.length === 0 ? (
              <p className="empty-state">{t.historyEmpty}</p>
            ) : (
              <ul className="history-list">
                {[...history].reverse().map((h, i) => (
                  <li key={`${h.at}-${i}`} className="panel history-row">
                    <div className="history-meta">
                      <time dateTime={new Date(h.at * 1000).toISOString()}>
                        {new Intl.DateTimeFormat(uiLang, {
                          dateStyle: "medium",
                          timeStyle: "short",
                        }).format(new Date(h.at * 1000))}
                      </time>
                      <span dir="auto">
                        {LANG_BY_CODE.get(h.language)?.native ?? h.language}
                        {" · "}
                        {fill(t.historySeconds, { n: h.duration_s.toFixed(1) })}
                      </span>
                      <button
                        type="button"
                        className="btn ghost small"
                        onClick={() => copyText(h.text, `h-${i}`)}
                      >
                        {copiedKey === `h-${i}` ? t.copied : t.copy}
                      </button>
                    </div>
                    <p dir="auto">{h.text}</p>
                  </li>
                ))}
              </ul>
            )}
          </section>
        ) : view === "models" ? (
          <section aria-labelledby="models-title">
            <div className="view-head"><h2 id="models-title">{t.modelsTitle}</h2></div>
            <p className="hint view-intro">{t.modelsHint}</p>
            <input
              className="pack-search"
              value={packQuery}
              onChange={(e) => setPackQuery(e.target.value)}
              placeholder={t.packSearch}
              dir="auto"
              aria-label={t.packSearch}
            />
            {downloadFailed && <p className="hint">{t.retryDownload}</p>}
            <ul className="pack-list">
              {visiblePacks.map((p) => {
                const selected = p.id === (activePack?.id ?? packId);
                const downloadingThis = downloadingPackId === p.id && downloadPct !== null;
                return (
                  <li key={p.id} className={selected ? "panel pack-row selected" : "panel pack-row"}>
                    <div className="pack-main">
                      <div className="pack-title" dir="auto">
                        {packTitle(p, uiLang)}
                        {p.default && <span className="pack-tag">{t.packRecommended}</span>}
                        {selected && <span className="pack-tag">{t.packSelected}</span>}
                      </div>
                      <div className="pack-langs">
                        {orderedPackLanguages(p).map((code) => {
                          const l = LANG_BY_CODE.get(code);
                          return (
                            <span key={code} dir={l?.rtl ? "rtl" : "ltr"} lang={code}>
                              {l ? l.native : code}
                            </span>
                          );
                        })}
                      </div>
                      <p className="pack-desc">{packDescription(p, uiLang)}</p>
                      <div className="pack-meta">
                        {p.installed ? `${t.packDownloaded} ✓` : formatPackSize(p.total_bytes, uiLang)}
                      </div>
                      {downloadingThis && downloadProgress}
                    </div>
                    <div className="pack-action">
                      {selected && p.installed ? (
                        <button type="button" className="btn" disabled>{t.packSelected}</button>
                      ) : downloadingThis ? (
                        <button type="button" className="btn" disabled>
                          {t.downloading} <span dir="ltr">{downloadPct}%</span>
                        </button>
                      ) : p.installed ? (
                        <button
                          type="button"
                          className="btn"
                          disabled={dictating}
                          onClick={() =>
                            changeSelection(
                              p.id,
                              lang !== "auto" && p.languages.includes(lang) ? lang : "auto",
                            )
                          }
                        >
                          {t.packSelect}
                        </button>
                      ) : (
                        <button
                          type="button"
                          className="btn"
                          disabled={downloadPct !== null}
                          onClick={() => setPendingDownload(p)}
                        >
                          {t.packDownload}
                        </button>
                      )}
                    </div>
                  </li>
                );
              })}
              {visiblePacks.length === 0 && <li className="empty-state">{t.packNoResults}</li>}
            </ul>
            <p className="hint">{t.packQualityNote}</p>
          </section>
        ) : view === "dictionary" ? (
          <section aria-labelledby="dict-title">
            <div className="view-head">
              <h2 id="dict-title">{t.dictionaryTitle}</h2>
              <span className="hint">{fill(t.dictCount, { n: dictRows.length })}</span>
            </div>
            <p className="hint view-intro">{t.dictHint}</p>
            {dictRows.length === 0 ? (
              <p className="empty-state">{t.dictEmpty}</p>
            ) : (
              <ul className="dict-list">
                {dictRows.map(([spoken, written], i) => (
                  <li key={i} className="dict-row">
                    <label className="field">
                      {t.dictSpoken}
                      <input
                        value={spoken}
                        dir="auto"
                        onChange={(e) =>
                          setDictRows((rows) => rows.map((r, j) => (j === i ? [e.target.value, r[1]] : r)))
                        }
                      />
                    </label>
                    <span className="dict-arrow" aria-hidden="true">→</span>
                    <label className="field">
                      {t.dictWritten}
                      <input
                        value={written}
                        dir="auto"
                        onChange={(e) =>
                          setDictRows((rows) => rows.map((r, j) => (j === i ? [r[0], e.target.value] : r)))
                        }
                      />
                    </label>
                    <button
                      type="button"
                      className="btn ghost small"
                      aria-label={t.dictRemove}
                      onClick={() => setDictRows((rows) => rows.filter((_, j) => j !== i))}
                    >
                      ✕
                    </button>
                  </li>
                ))}
              </ul>
            )}
            <div className="row-actions">
              <button
                type="button"
                className="btn ghost"
                onClick={() => setDictRows((rows) => [...rows, ["", ""]])}
              >
                {t.dictAdd}
              </button>
              <button type="button" className="btn" onClick={saveSettings} disabled={!dirty && !demo}>
                {t.saveSettings}
              </button>
              {dirty && <span className="hint">{t.unsavedChanges}</span>}
            </div>
          </section>
        ) : settings ? (
          <section aria-labelledby="settings-title">
            <div className="view-head"><h2 id="settings-title">{t.settings}</h2></div>
            <p className="hint view-intro">{t.settingsIntro}</p>

            <div className="panel settings-section">
              <h3>{t.secAppearance}</h3>
              <ThemeSettings
                t={t}
                prefs={prefs}
                effectivePref={effectiveThemePref}
                onChange={setPrefs}
              />
              <h4>{t.miniTitle}</h4>
              <p className="hint">{t.miniHint}</p>
              <label className="check">
                <input
                  type="checkbox"
                  checked={prefs.miniEnabled}
                  onChange={(e) => setMini(e.target.checked, prefs.miniPinned)}
                />
                {t.miniEnable}
              </label>
              <label className="check">
                <input
                  type="checkbox"
                  checked={prefs.miniPinned}
                  onChange={(e) => setMini(prefs.miniEnabled, e.target.checked)}
                />
                {t.miniPin}
              </label>
            </div>

            <div className="panel settings-section">
              <h3>{t.secLanguage}</h3>
              <label className="field">
                {t.uiLanguage}
                <select
                  value={prefs.uiLang}
                  onChange={(e) => setPrefs({ uiLang: e.target.value as UiLangPref })}
                >
                  <option value="auto">{t.languageAuto}</option>
                  <option value="fa">فارسی</option>
                  <option value="en">English</option>
                  <option value="ar">العربية</option>
                </select>
              </label>
              <p className="hint">{t.interfaceLanguageHint}</p>
              <label className="field">
                {t.spokenLanguage}
                <select
                  value={lang}
                  disabled={dictating}
                  onChange={(e) => changeSelection(activePack?.id ?? packId, e.target.value)}
                >
                  <option value="auto">{t.auto}</option>
                  {DICTATION_LANGUAGES.filter((l) => packLanguages.includes(l.code)).map((l) => (
                    <option key={l.code} value={l.code}>
                      {l.native} ({l.english})
                    </option>
                  ))}
                </select>
              </label>
              <p className="hint">{t.spokenLanguageHint}</p>
            </div>

            <div className="panel settings-section">
              <h3>{t.secVoice}</h3>
              <label className="field">
                {t.microphone}
                <select
                  value={settings.mic_device ?? ""}
                  onChange={(e) => patch({ mic_device: e.target.value || null })}
                >
                  <option value="">{t.defaultMicrophone}</option>
                  {mics.map((m) => (
                    <option key={m} value={m}>{m}</option>
                  ))}
                  {settings.mic_device && !mics.includes(settings.mic_device) && (
                    <option value={settings.mic_device}>{settings.mic_device}</option>
                  )}
                </select>
              </label>
              <label className="field">
                {t.dictationPerf}
                <select
                  value={settings.dictation_perf}
                  onChange={(e) => patch({ dictation_perf: e.target.value })}
                >
                  <option value="auto">{t.auto}</option>
                  <option value="low">{t.perfLow}</option>
                  <option value="balanced">{t.perfBalanced}</option>
                  <option value="max">{t.perfMax}</option>
                </select>
              </label>
              <p className="hint">{t.dictationPerfHint}</p>
              <label className="field">
                {t.hotkey}
                <input value={settings.hotkey} onChange={(e) => patch({ hotkey: e.target.value })} dir="ltr" />
              </label>
              {(
                [
                  ["push_to_talk", t.pushToTalk],
                  ["insert_text", t.insertText],
                  ["clipboard_fallback", t.clipboardFallback],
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
                  {t.insertion}: {sessionLabel(diag.session)} · {methodLabel(diag.method)}
                  <br />
                  <span dir="ltr">
                    wl-copy {diag.wl_copy ? "✓" : "—"} · wtype {diag.wtype ? "✓" : "—"} ·
                    ydotool {diag.ydotool ? "✓" : "—"} · enigo {diag.enigo ? "✓" : "—"}
                  </span>
                </p>
              )}
              {diag?.session === "wayland" && <p className="hint">{t.waylandInsertionHint}</p>}
              <p className="hint">{t.overlayHint}</p>
            </div>

            <div className="panel settings-section">
              <h3>{t.secModels}</h3>
              <p className="hint" dir="auto">
                {fill(t.activePackSummary, {
                  name: activePack ? packTitle(activePack, uiLang) : "—",
                })}
              </p>
              <button type="button" className="btn ghost" onClick={() => setView("models")}>
                {t.openModels}
              </button>
            </div>

            <div className="panel settings-section">
              <h3>{t.secTranslation}</h3>
              <label className="check">
                <input
                  type="checkbox"
                  checked={settings.translation_enabled}
                  onChange={(e) => patch({ translation_enabled: e.target.checked })}
                />
                {t.translationEnable}
              </label>
              <label className="field">
                {t.translationSource}
                <select
                  value={settings.translation_source}
                  onChange={(e) => patch({ translation_source: e.target.value })}
                >
                  {DICTATION_LANGUAGES.map((l) => (
                    <option key={l.code} value={l.code}>
                      {l.native} ({l.english})
                    </option>
                  ))}
                </select>
              </label>
              <label className="field">
                {t.translationTarget}
                <select
                  value={settings.translation_target}
                  onChange={(e) => patch({ translation_target: e.target.value })}
                >
                  {DICTATION_LANGUAGES.map((l) => (
                    <option key={l.code} value={l.code}>
                      {l.native} ({l.english})
                    </option>
                  ))}
                </select>
              </label>
              <label className="field">
                {t.translationEngine}
                <select
                  value={settings.translation_engine}
                  onChange={(e) => patch({ translation_engine: e.target.value })}
                >
                  <option value="auto">{t.translationEngineAuto}</option>
                  <option value="tinytranslate">{t.translationEngineTiny}</option>
                  <option value="bergamot">{t.translationEngineBergamot}</option>
                </select>
              </label>
              <label className="field">
                {t.translationBeam}
                <select
                  value={settings.translation_beam}
                  onChange={(e) =>
                    patch({ translation_beam: Number(e.target.value) })
                  }
                >
                  <option value={1}>{t.translationBeam1}</option>
                  <option value={2}>{t.translationBeam2}</option>
                  <option value={4}>{t.translationBeam4}</option>
                </select>
              </label>
              <p className="hint">{t.translationHint}</p>
              {translationStatus &&
                (() => {
                  const tt = translationStatus.tinytranslate;
                  const src = tt.languages.find(
                    (l) => l.language === settings.translation_source,
                  );
                  const tgt = tt.languages.find(
                    (l) => l.language === settings.translation_target,
                  );
                  const ttInstalled =
                    tt.core_installed &&
                    !!src?.emb_installed &&
                    !!src?.in_installed &&
                    !!tgt?.emb_installed &&
                    !!tgt?.out_installed;
                  const ttDownload =
                    (tt.core_installed ? 0 : tt.core_download_bytes) +
                    (src && !src.emb_installed ? src.emb_download_bytes : 0) +
                    (src && !src.in_installed ? src.in_download_bytes : 0) +
                    (tgt && !tgt.emb_installed ? tgt.emb_download_bytes : 0) +
                    (tgt && !tgt.out_installed ? tgt.out_download_bytes : 0);
                  const ttOnDisk =
                    tt.core_on_disk_bytes +
                    (src?.on_disk_bytes ?? 0) +
                    (tgt?.on_disk_bytes ?? 0);
                  return (
                    <>
                      <p className="hint" dir="auto">
                        <span dir="ltr">
                          TinyTranslate {settings.translation_source} →{" "}
                          {settings.translation_target}
                        </span>{" "}
                        ·{" "}
                        {ttInstalled
                          ? fill(t.translationInstalled, {
                              mb: (ttOnDisk / 1e6).toFixed(1),
                            })
                          : fill(t.translationNotDownloaded, {
                              mb: (ttDownload / 1e6).toFixed(1),
                            })}{" "}
                        {ttInstalled ? (
                          <button
                            type="button"
                            className="btn ghost"
                            disabled={translationBusy}
                            onClick={() =>
                              deleteTranslation(
                                settings.translation_source,
                                settings.translation_target,
                                "tinytranslate",
                              )
                            }
                          >
                            {t.translationDelete}
                          </button>
                        ) : (
                          <button
                            type="button"
                            className="btn ghost"
                            disabled={
                              translationBusy ||
                              settings.translation_source ===
                                settings.translation_target
                            }
                            onClick={() =>
                              downloadTranslation(
                                settings.translation_source,
                                settings.translation_target,
                                "tinytranslate",
                              )
                            }
                          >
                            {t.translationDownload}
                          </button>
                        )}
                      </p>
                      <p className="hint" dir="auto">
                        {t.translationCore} ·{" "}
                        {tt.core_installed
                          ? fill(t.translationInstalled, {
                              mb: (tt.core_on_disk_bytes / 1e6).toFixed(1),
                            })
                          : fill(t.translationNotDownloaded, {
                              mb: (tt.core_download_bytes / 1e6).toFixed(1),
                            })}
                      </p>
                      {[src, tgt]
                        .filter(
                          (l, i, arr) =>
                            !!l && arr.findIndex((x) => x?.language === l.language) === i,
                        )
                        .map(
                          (l) =>
                            l && (
                              <p key={l.language} className="hint" dir="auto">
                                <span dir="ltr">{l.language}</span> ·{" "}
                                {fill(t.translationInstalled, {
                                  mb: (l.on_disk_bytes / 1e6).toFixed(1),
                                })}{" "}
                                {l.on_disk_bytes > 0 && (
                                  <button
                                    type="button"
                                    className="btn ghost"
                                    disabled={translationBusy}
                                    onClick={() =>
                                      deleteTranslationLanguage(l.language)
                                    }
                                  >
                                    {t.translationDeleteLanguage}
                                  </button>
                                )}
                              </p>
                            ),
                        )}
                    </>
                  );
                })()}
              {translationStatus?.pairs.map((pair) => (
                <p key={pair.id} className="hint" dir="auto">
                  <span dir="ltr">
                    Bergamot {pair.source} → {pair.target}
                  </span>{" "}
                  ·{" "}
                  {pair.installed
                    ? fill(t.translationInstalled, {
                        mb: (pair.on_disk_bytes / 1e6).toFixed(1),
                      })
                    : fill(t.translationNotDownloaded, {
                        mb: (pair.download_bytes / 1e6).toFixed(1),
                      })}{" "}
                  {pair.installed ? (
                    <button
                      type="button"
                      className="btn ghost"
                      disabled={translationBusy}
                      onClick={() =>
                        deleteTranslation(pair.source, pair.target, "bergamot")
                      }
                    >
                      {t.translationDelete}
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="btn ghost"
                      disabled={translationBusy}
                      onClick={() =>
                        downloadTranslation(pair.source, pair.target, "bergamot")
                      }
                    >
                      {t.translationDownload}
                    </button>
                  )}
                </p>
              ))}
              {translationStatus && (
                <p className="hint">
                  {fill(t.translationCoverage, {
                    n: translationStatus.upstream_directions,
                    langs: translationStatus.upstream_languages,
                  })}
                </p>
              )}
            </div>

            <div className="panel settings-section">
              <h3>{t.secDictionary}</h3>
              <p className="hint">{fill(t.dictCount, { n: dictRows.length })} — {t.dictHint}</p>
              <button type="button" className="btn ghost" onClick={() => setView("dictionary")}>
                {t.openDictionary}
              </button>
            </div>

            <div className="panel settings-section">
              <h3>{t.secHistory}</h3>
              <label className="check">
                <input
                  type="checkbox"
                  checked={settings.keep_history}
                  onChange={(e) => patch({ keep_history: e.target.checked })}
                />
                {t.keepHistory}
              </label>
              <p className="hint">{t.keepHistoryHint}</p>
              <button type="button" className="btn ghost" onClick={() => setView("history")}>
                {t.history}
              </button>
            </div>

            <div className="panel settings-section">
              <h3>{t.secUpdates}</h3>
              <p className="hint">
                {t.currentVersion}: <span dir="ltr">{appVersion}</span>
              </p>
              <label className="field">
                {t.updateCheckPref}
                <select
                  value={prefs.updateCheck}
                  onChange={(e) => setPrefs({ updateCheck: e.target.value as UpdateCheckPref })}
                >
                  <option value="auto">{t.updateAuto}</option>
                  <option value="manual">{t.updateManual}</option>
                  <option value="off">{t.updateOff}</option>
                </select>
              </label>
              <label className="field">
                {t.updateMetadataUrl}
                <input
                  type="url"
                  dir="ltr"
                  placeholder="https://…"
                  value={prefs.updateMetadataUrl}
                  onChange={(e) => setPrefs({ updateMetadataUrl: e.target.value })}
                />
              </label>
              <p className="hint">{t.updateMetadataUrlHint}</p>
              <button
                type="button"
                className="btn ghost"
                disabled={updateChecking}
                aria-busy={updateChecking}
                onClick={() => void checkForUpdates()}
              >
                {updateChecking ? t.updateChecking : t.checkNow}
              </button>
              <p className="hint">{t.updateNote}</p>
              {updateResult && <p className="hint" role="status">{updateResult}</p>}
            </div>

            <div className="panel settings-section">
              <h3>{t.secPrivacy}</h3>
              <p className="hint">{t.privacyBody}</p>
            </div>

            <div className="panel settings-section">
              <h3>{t.secAdvanced}</h3>
              <p className="hint">{t.advancedHint}</p>
              <label className="check">
                <input
                  type="checkbox"
                  checked={settings.start_on_login}
                  onChange={(e) => patch({ start_on_login: e.target.checked })}
                />
                {t.startOnLogin}
              </label>
              <p className="hint">{t.startOnLoginHint}</p>
              <button
                type="button"
                className="btn ghost"
                onClick={() => {
                  setPrefs({ onboarded: false });
                  showNotice(t.onboardingResetDone);
                }}
              >
                {t.resetOnboarding}
              </button>
            </div>

            <McpSettings uiLang={uiLang} demo={Boolean(demo)} />

            <div className="save-bar">
              {dirty && <span className="hint">{t.unsavedChanges}</span>}
              <button type="button" className="btn" onClick={saveSettings} disabled={!dirty && !demo}>
                {t.saveSettings}
              </button>
            </div>
          </section>
        ) : null}

        {pendingDownload && (
          <div className="modal-backdrop" role="presentation" onClick={() => setPendingDownload(null)}>
            <div
              className="modal panel"
              role="alertdialog"
              aria-modal="true"
              aria-labelledby="dl-title"
              aria-describedby="dl-body"
              onClick={(e) => e.stopPropagation()}
            >
              <h3 id="dl-title">{t.downloadConfirmTitle}</h3>
              <p id="dl-body" dir="auto">
                {fill(t.downloadConfirmBody, {
                  name: packTitle(pendingDownload, uiLang),
                  size: formatPackSize(pendingDownload.total_bytes, uiLang),
                })}
              </p>
              <div className="row-actions">
                <button type="button" className="btn" autoFocus onClick={() => downloadPack(pendingDownload.id)}>
                  {t.downloadConfirmYes}
                </button>
                <button type="button" className="btn ghost" onClick={() => setPendingDownload(null)}>
                  {t.notNow}
                </button>
              </div>
            </div>
          </div>
        )}
      </main>
    </div>
  );
}

function Onboarding({
  t,
  uiLang,
  uiLangPref,
  packs,
  downloadPct,
  downloadingPackId,
  onUiLang,
  onDownload,
  onFinish,
  onSkip,
}: {
  t: Strings;
  uiLang: UiLang;
  uiLangPref: UiLangPref;
  packs: PackInfo[];
  downloadPct: number | null;
  downloadingPackId: string | null;
  onUiLang: (pref: UiLangPref) => void;
  onDownload: (pack: PackInfo) => void;
  onFinish: (pack: PackInfo | null, spokenLang: string) => void;
  onSkip: () => void;
}) {
  const [step, setStep] = useState(0);
  const [spoken, setSpoken] = useState<string[]>(["fa", "en"]);
  const total = 6;

  // Recommended pack: prefer an INSTALLED pack covering the chosen
  // spoken languages (any covering pack counts — e.g. en-es-it-pt
  // installed and English chosen needs no download), else the
  // smallest pack covering them all, else the default pack.
  const recommended = recommendedPack(packs, spoken);
  const spokenLang = spoken.length === 1 ? spoken[0] : "auto";
  const downloadingThis =
    recommended !== null && downloadingPackId === recommended.id && downloadPct !== null;

  const toggleSpoken = (code: string) =>
    setSpoken((prev) =>
      prev.includes(code) ? prev.filter((c) => c !== code) : [...prev, code],
    );

  const titles = [t.obWelcomeTitle, t.obInterfaceTitle, t.obSpokenTitle, t.obModelTitle, t.obMicTitle, t.obFinishTitle];
  const bodies = [t.obWelcomeBody, t.obInterfaceBody, t.obSpokenBody, t.obModelBody, t.obMicBody, t.obFinishBody];

  return (
    <section className="onboarding panel" aria-labelledby="ob-title">
      <div className="ob-head">
        <VoiceprintMark />
        <span className="hint">{fill(t.obStepOf, { n: step + 1, total })}</span>
      </div>
      <div className="ob-progress" aria-hidden="true">
        {Array.from({ length: total }, (_, i) => (
          <span key={i} className={i <= step ? "ob-bar done" : "ob-bar"} />
        ))}
      </div>
      <h2 id="ob-title">{titles[step]}</h2>
      <p className="ob-body">{bodies[step]}</p>

      {step === 1 && (
        <div className="choice-grid" role="radiogroup" aria-label={t.uiLanguage}>
          {(
            [
              ["auto", t.languageAuto],
              ["fa", "فارسی"],
              ["en", "English"],
              ["ar", "العربية"],
            ] as [UiLangPref, string][]
          ).map(([value, label]) => (
            <button
              key={value}
              type="button"
              role="radio"
              aria-checked={uiLangPref === value}
              className={uiLangPref === value ? "choice active" : "choice"}
              onClick={() => onUiLang(value)}
            >
              {label}
            </button>
          ))}
        </div>
      )}

      {step === 2 && (
        <div className="choice-grid" aria-label={t.spokenLanguage}>
          {(
            [
              ["fa", "فارسی"],
              ["en", "English"],
              ["ar", "العربية"],
            ] as [string, string][]
          ).map(([code, label]) => (
            <button
              key={code}
              type="button"
              aria-pressed={spoken.includes(code)}
              className={spoken.includes(code) ? "choice active" : "choice"}
              onClick={() => toggleSpoken(code)}
            >
              {label}
            </button>
          ))}
        </div>
      )}

      {step === 3 && recommended && (
        <div className="ob-model">
          <p className="pack-title" dir="auto">
            {packTitle(recommended, uiLang)}
            <span className="pack-tag">{t.obModelRecommended}</span>
          </p>
          <p className="hint">{packDescription(recommended, uiLang)}</p>
          {recommended.installed ? (
            <p className="hint">{t.obModelInstalled}</p>
          ) : (
            <>
              <p className="hint">
                {fill(t.obModelSize, { size: formatPackSize(recommended.total_bytes, uiLang) })}
              </p>
              {downloadingThis ? (
                <div className="download-progress">
                  <div className="bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={downloadPct ?? 0} aria-label={t.downloading}>
                    <div style={{ width: `${downloadPct ?? 0}%` }} />
                  </div>
                  <span dir="ltr">{downloadPct}%</span>
                </div>
              ) : (
                <div className="row-actions">
                  <button type="button" className="btn" onClick={() => onDownload(recommended)}>
                    {t.obDownloadNow}
                  </button>
                  <span className="hint">{t.obSkipDownload}</span>
                </div>
              )}
            </>
          )}
        </div>
      )}

      <div className="ob-actions">
        <button type="button" className="btn ghost" onClick={onSkip}>
          {t.obSkip}
        </button>
        <span className="spacer" />
        {step > 0 && (
          <button type="button" className="btn ghost" onClick={() => setStep(step - 1)}>
            {t.obBack}
          </button>
        )}
        {step < total - 1 ? (
          <button
            type="button"
            className="btn"
            disabled={step === 2 && spoken.length === 0}
            onClick={() => setStep(step + 1)}
          >
            {t.obNext}
          </button>
        ) : (
          <button type="button" className="btn" onClick={() => onFinish(recommended, spokenLang)}>
            {t.obFinish}
          </button>
        )}
      </div>
    </section>
  );
}

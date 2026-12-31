// Floating Mini Voice Studio — the compact second window
// (index.html?window=mini, created from Rust; see lib.rs
// set_mini_window). Since 0.4.0 integration the "mini" label is in
// capabilities/default.json (same minimal core:event listen set as
// "main"), so it listens to mini-pin events for instant sync. The
// state snapshot still polls get_mini_state ~4×/s: elapsed time and
// the mic-level waveform need periodic sampling anyway, polling is
// local IPC only, and it self-heals if an event is ever missed. A
// full event-switch of the snapshot remains future work until it
// can be verified in a real GUI session.
//
// States: idle / recording / transcribing / completed / error,
// driven by the real backend snapshot (mic level, live transcript,
// elapsed). Demo mode (?window=mini&demo=1&state=recording) renders
// labelled sample data and invokes nothing.
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { DEMO_LEVELS, DEMO_TRANSCRIPT, demoParams } from "./demo";
import { applyDocumentLang, isUiLang, strings, type UiLang } from "./i18n";
import { loadPrefs } from "./prefs";
import { applyThemePref, type ThemePrefShape } from "./theme";
import type { DictationPhase } from "./types";

interface MiniState {
  state: DictationPhase;
  text: string;
  error: string | null;
  level: number;
  elapsed_ms: number;
  lang: string;
  pinned: boolean;
}

const BAR_COUNT = 28;

function formatElapsed(ms: number): string {
  const total = Math.floor(ms / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}

export default function MiniStudio() {
  const demo = demoParams();
  const [lang, setLang] = useState<UiLang>(demo?.lang ?? "fa");
  const t = strings[lang];
  const [phase, setPhase] = useState<DictationPhase>(
    demo?.state === "recording" || demo?.state === "transcribing" ||
      demo?.state === "completed" || demo?.state === "error"
      ? demo.state
      : "idle",
  );
  const [text, setText] = useState(demo ? DEMO_TRANSCRIPT[demo.lang ?? "fa"] : "");
  const [error, setError] = useState<string | null>(null);
  const [elapsed, setElapsed] = useState(demo?.state === "recording" ? 42_000 : 0);
  const [pinned, setPinned] = useState(true);
  const [levels, setLevels] = useState<number[]>(
    demo?.state === "recording" ? DEMO_LEVELS.slice(-BAR_COUNT) : Array(BAR_COUNT).fill(0),
  );
  const [copied, setCopied] = useState(false);
  const phaseRef = useRef(phase);
  phaseRef.current = phase;

  // Follow the main window's theme/accent: re-read prefs on mount,
  // on cross-window storage events, and in the snapshot poll below
  // (storage events do not fire between Tauri webviews everywhere).
  const applyStoredTheme = () => {
    const { prefs } = loadPrefs();
    const pref: ThemePrefShape = {
      theme: demo?.theme ?? prefs.theme,
      accentDark: demo?.accent
        ? { kind: "curated", id: demo.accent }
        : prefs.accentDark,
      accentLight: demo?.accent
        ? { kind: "curated", id: demo.accent }
        : prefs.accentLight,
      customTheme: prefs.customTheme,
    };
    applyThemePref(pref);
  };
  useEffect(() => {
    applyStoredTheme();
    applyDocumentLang(lang);
    const onStorage = () => applyStoredTheme();
    window.addEventListener("storage", onStorage);
    return () => window.removeEventListener("storage", onStorage);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [lang, demo?.theme, demo?.accent]);

  // Instant pin sync via event (capability added in integration);
  // the poll below remains the source of truth and covers misses.
  useEffect(() => {
    if (demo) return;
    const un = listen<boolean>("mini-pin", (e) => setPinned(e.payload)).catch(
      () => () => {},
    );
    return () => {
      void un.then((f) => f());
    };
  }, [demo]);

  // Poll the real backend snapshot (see header note).
  useEffect(() => {
    if (demo) return;
    let cancelled = false;
    const tick = async () => {
      applyStoredTheme();
      try {
        const s = await invoke<MiniState>("get_mini_state");
        if (cancelled) return;
        if (isUiLang(s.lang)) setLang(s.lang);
        setPhase(s.state);
        setText(s.text);
        setError(s.error);
        setElapsed(s.elapsed_ms);
        setPinned(s.pinned);
        if (s.state === "recording") {
          setLevels((prev) => [...prev.slice(1), Math.min(1, Math.max(0, s.level))]);
        }
      } catch {
        // Backend not reachable (e.g. plain browser): stay idle
        // rather than inventing a state.
      }
    };
    tick();
    const id = window.setInterval(tick, 250);
    return () => {
      cancelled = true;
      window.clearInterval(id);
    };
  }, [demo]);

  const call = (cmd: string, args?: Record<string, unknown>) => {
    if (demo) return;
    invoke(cmd, args).catch((e) => setError(String(e)));
  };

  const toggle = () => {
    if (demo) {
      setPhase(phase === "recording" ? "completed" : "recording");
      return;
    }
    if (phase === "recording") call("stop_dictation");
    else call("start_dictation", {});
  };

  const copy = async () => {
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      setError(t.copyFailed);
    }
  };

  const label =
    phase === "recording"
      ? t.stateRecording
      : phase === "transcribing"
        ? t.stateTranscribing
        : phase === "completed"
          ? t.stateCompleted
          : phase === "error"
            ? t.stateError
            : t.stateIdle;

  return (
    <div className="mini" data-phase={phase}>
      <div
        className="mini-head"
        onMouseDown={(e) => {
          // Drag the frameless window via a custom Rust command
          // (start_dragging); buttons stop propagation below.
          if (e.button === 0 && !demo) invoke("start_mini_drag").catch(() => {});
        }}
      >
        <span className="mini-brand" aria-hidden="true">
          <span className="voiceprint" aria-hidden="true">
            <i /><i /><i /><i /><i />
          </span>
          {t.appName}
        </span>
        {demo && <span className="demo-badge">{t.demoBadge}</span>}
        <span className="mini-actions" onMouseDown={(e) => e.stopPropagation()}>
          <button
            type="button"
            className={pinned ? "icon-btn active" : "icon-btn"}
            aria-pressed={pinned}
            aria-label={t.miniPin}
            title={t.miniPin}
            onClick={() => {
              const next = !pinned;
              setPinned(next);
              call("set_mini_pinned", { pinned: next });
            }}
          >
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M9.5 1.5 14.5 6.5 11 7.5 9 11 7.5 9.5 4 13 3 12 6.5 8.5 5 7 8.5 5Z" fill="currentColor"/></svg>
          </button>
          <button
            type="button"
            className="icon-btn"
            aria-label={t.miniExpand}
            title={t.miniExpand}
            onClick={() => call("expand_main_window")}
          >
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M9 2h5v5M14 2 9.5 6.5M7 14H2V9M2 14l4.5-4.5" stroke="currentColor" strokeWidth="1.8" fill="none" strokeLinecap="round"/></svg>
          </button>
          <button
            type="button"
            className="icon-btn"
            aria-label={t.miniClose}
            title={t.miniClose}
            onClick={() => call("set_mini_window", { enabled: false, pinned })}
          >
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="m3 3 10 10M13 3 3 13" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round"/></svg>
          </button>
        </span>
      </div>

      <div className="mini-status" role="status">
        <span className={`phase-dot ${phase}`} aria-hidden="true" />
        <span>{label}</span>
        {(phase === "recording" || phase === "transcribing") && (
          <span className="mini-timer" dir="ltr">{formatElapsed(elapsed)}</span>
        )}
      </div>

      <div className={`waveform mini-wave phase-${phase}`} role="img" aria-label={t.waveformLabel}>
        {levels.map((v, i) => (
          <span
            key={i}
            style={{ height: `${phase === "recording" ? 4 + Math.round(v * 26) : 4}px` }}
          />
        ))}
      </div>

      <p className="mini-text" dir="auto">
        {phase === "error" && error ? error : text || t.transcriptEmpty}
      </p>

      <div className="mini-controls">
        <button
          type="button"
          className={phase === "recording" ? "btn record recording" : "btn record"}
          onClick={toggle}
          disabled={phase === "transcribing"}
        >
          {phase === "recording" ? t.stop : t.start}
        </button>
        {phase === "recording" && (
          <button type="button" className="btn ghost" onClick={() => call("cancel_dictation")}>
            {t.cancel}
          </button>
        )}
        <button type="button" className="btn ghost" onClick={copy} disabled={!text}>
          {copied ? t.copied : t.copy}
        </button>
      </div>
    </div>
  );
}

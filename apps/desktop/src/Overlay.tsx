import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { strings, type UiLang } from "./i18n";
import { loadPrefs } from "./prefs";
import { applyThemePref } from "./theme";

// Recording overlay pill. The Rust side owns the window (show/hide,
// position, auto-hide timing) and pushes `overlay-state` events;
// this component only renders. It never takes focus: the window is
// created focusable(false) + click-through (see lib.rs), so the
// insertion target keeps keyboard focus while dictating.
type OverlayState =
  | "hidden"
  | "recording"
  | "transcribing"
  | "inserted"
  | "copied"
  | "failed"
  | "cancelled";

interface OverlayPayload {
  state: OverlayState;
  lang: string;
  elapsed_ms: number;
}

const BAR_COUNT = 18;
const LEVEL_INTERVAL_MS = 50; // ~20 Hz, matches the Rust emit cadence cap

function formatElapsed(ms: number): string {
  const total = Math.floor(ms / 1000);
  const m = Math.floor(total / 60);
  const s = total % 60;
  return `${m}:${String(s).padStart(2, "0")}`;
}

export default function Overlay() {
  const [state, setState] = useState<OverlayState>("hidden");
  const [lang, setLang] = useState<UiLang>("fa");
  const [elapsed, setElapsed] = useState(0);
  const [levels, setLevels] = useState<number[]>(() =>
    Array(BAR_COUNT).fill(0),
  );
  const [session, setSession] = useState(0);
  const startedAt = useRef<number | null>(null);
  const lastLevelAt = useRef(0);
  const smoothLevel = useRef(0);
  const stateRef = useRef(state);
  stateRef.current = state;

  useEffect(() => {
    // Follow the main window's theme/accent/custom theme. Re-read
    // on every overlay-state event (each dictation) and on storage
    // events, so a theme change never needs an app restart.
    const applyStoredTheme = () => applyThemePref(loadPrefs().prefs);
    applyStoredTheme();
    window.addEventListener("storage", applyStoredTheme);
    const apply = (p: OverlayPayload) => {
      applyStoredTheme();
      const uiLang: UiLang = p.lang === "en" || p.lang === "ar" ? p.lang : "fa";
      setLang(uiLang);
      document.documentElement.lang = uiLang;
      document.documentElement.dir = uiLang === "en" ? "ltr" : "rtl";
      if (p.state === "recording" && stateRef.current !== "recording") {
        // New dictation: restart timer (offset by any time already
        // elapsed, e.g. when this webview loaded mid-recording) and
        // replay the pop-in animation.
        startedAt.current = Date.now() - (p.elapsed_ms || 0);
        setElapsed(p.elapsed_ms || 0);
        setLevels(Array(BAR_COUNT).fill(0));
        smoothLevel.current = 0;
        setSession((n) => n + 1);
      }
      if (p.state === "hidden") startedAt.current = null;
      setState(p.state);
    };
    const unlisteners = [
      listen<OverlayPayload>("overlay-state", (e) => apply(e.payload)),
      listen<number>("mic-level", (e) => {
        if (stateRef.current !== "recording") return;
        const now = performance.now();
        if (now - lastLevelAt.current < LEVEL_INTERVAL_MS) return;
        lastLevelAt.current = now;
        // Fast attack, slow decay so bars fall smoothly between chunks.
        smoothLevel.current = Math.max(e.payload, smoothLevel.current * 0.72);
        const v = Math.min(1, smoothLevel.current);
        setLevels((prev) => [...prev.slice(1), v]);
      }),
    ];
    // The window exists (hidden) from startup, but on a first launch
    // via --toggle dictation may start before this webview listens;
    // fetch the current snapshot so the pill is never blank.
    invoke<OverlayPayload>("get_overlay_state")
      .then(apply)
      .catch(() => {});
    return () => {
      window.removeEventListener("storage", applyStoredTheme);
      unlisteners.forEach((p) => p.then((f) => f()));
    };
  }, []);

  useEffect(() => {
    if (state !== "recording" && state !== "transcribing") return;
    const id = window.setInterval(() => {
      if (startedAt.current != null) {
        setElapsed(Date.now() - startedAt.current);
      }
    }, 250);
    return () => window.clearInterval(id);
  }, [state]);

  if (state === "hidden") return null;
  const t = strings[lang];
  const label =
    state === "recording"
      ? t.overlayRecording
      : state === "transcribing"
        ? t.overlayTranscribing
        : state === "inserted"
          ? t.overlayInserted
          : state === "copied"
            ? t.overlayCopied
            : state === "failed"
              ? t.overlayFailed
              : t.overlayCancelled;
  const showBars = state === "recording" || state === "transcribing";
  const showTimer = showBars;

  return (
    <div className="overlay-wrap">
      <div key={session} className={`pill ${state}`} role="status">
        <span className="dot" aria-hidden="true" />
        {showBars && (
          <span
            className={state === "transcribing" ? "bars busy" : "bars"}
            aria-hidden="true"
          >
            {levels.map((v, i) => (
              <span
                key={i}
                className="bar"
                style={
                  state === "recording"
                    ? { height: `${4 + Math.round(v * 18)}px` }
                    : undefined
                }
              />
            ))}
          </span>
        )}
        <span className="label">{label}</span>
        {showTimer && (
          <span className="timer" dir="ltr">
            {formatElapsed(elapsed)}
          </span>
        )}
      </div>
    </div>
  );
}

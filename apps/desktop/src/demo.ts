// Demo / sample-data mode for marketing screenshots of the REAL UI.
//
// Activated only by an explicit query string, e.g.
//   index.html?demo=1                 Studio, idle
//   index.html?demo=studio&state=recording&lang=fa&theme=pure-black
//   theme: pure-black|soft-dark|light|system (legacy dark = pure-black)
//   accent: violet|mint|blue|amber|rose|white (curated accent override)
//   index.html?demo=media|history|models|dictionary|settings|onboarding
//   index.html?window=mini&demo=1&state=recording
// In demo mode no Tauri command is invoked and nothing pretends a
// backend action succeeded: every screen carries a visible
// "Demo data" badge and banner, and controls only change local
// sample state. Normal launches (no ?demo) never touch this file's
// data.
import type { UiLang } from "./i18n";
import type { AccentId, ThemeModePref } from "./theme";
import type { HistoryEntry, PackInfo, SettingsDto, Status } from "./types";

export interface DemoParams {
  view: string;
  state: string;
  lang: UiLang | null;
  theme: ThemeModePref | null;
  accent: AccentId | null;
}

export function demoParams(search: string = window.location.search): DemoParams | null {
  const q = new URLSearchParams(search);
  if (!q.has("demo")) return null;
  const view = q.get("demo") || "studio";
  const lang = q.get("lang");
  const theme = q.get("theme");
  const accent = q.get("accent");
  return {
    view: view === "1" ? "studio" : view,
    state: q.get("state") || "idle",
    lang: lang === "fa" || lang === "en" || lang === "ar" ? lang : null,
    theme:
      theme === "pure-black" || theme === "dark"
        ? "pure-black"
        : theme === "soft-dark" || theme === "light" || theme === "system"
          ? theme
          : null,
    accent:
      accent === "violet" || accent === "mint" || accent === "blue" ||
      accent === "amber" || accent === "rose" || accent === "white"
        ? accent
        : null,
  };
}

/* Pack sizes are the real pinned-manifest totals (models/manifest.json),
   not invented round numbers — screenshots must not misstate downloads. */
export const DEMO_PACKS: PackInfo[] = [
  { id: "en-fa", languages: ["en", "fa"], total_bytes: 36_641_314, installed: true, default: true },
  { id: "ar", languages: ["ar"], total_bytes: 37_817_863, installed: true, default: false },
  { id: "fa", languages: ["fa"], total_bytes: 42_345_373, installed: false, default: false },
  { id: "en-es-it-pt", languages: ["en", "es", "it", "pt"], total_bytes: 38_731_524, installed: false, default: false },
  { id: "fr-de", languages: ["fr", "de"], total_bytes: 38_804_276, installed: false, default: false },
  { id: "tr-az", languages: ["tr", "az"], total_bytes: 37_843_179, installed: false, default: false },
];

export const DEMO_SETTINGS: SettingsDto = {
  ui_language: "fa",
  dictation_language: "fa",
  model_pack: "en-fa",
  hotkey: "Alt+Space",
  push_to_talk: false,
  insert_text: true,
  clipboard_fallback: true,
  start_on_login: false,
  keep_history: true,
  dictionary: [
    ["آواتایپ", "AvaType"],
    ["تینی ای اس آر", "TinyASR"],
  ],
  mic_device: null,
  dictation_perf: "auto",
  translation_enabled: false,
  translation_source: "fa",
  translation_target: "en",
  translation_engine: "auto",
  translation_beam: 1,
};

export const DEMO_STATUS: Status = {
  model_installed: true,
  model_dir: "/home/user/.local/share/avatype/models",
  dictating: false,
  pack_id: "en-fa",
  lang: "fa",
  downloading: false,
};

const now = Math.floor(Date.now() / 1000);
export const DEMO_HISTORY: HistoryEntry[] = [
  {
    at: now - 3600,
    language: "fa",
    text: "قرار فردا ساعت ده صبح توی دفتر برگزار می‌شه، لطفاً گزارش رو هم همراهت بیار.",
    duration_s: 6.4,
  },
  {
    at: now - 7200,
    language: "en",
    text: "The new build is ready — dictation works fully offline now.",
    duration_s: 4.1,
  },
  {
    at: now - 86400,
    language: "fa",
    text: "یادم باشه برای پروژهٔ AvaType اسکرین‌شات‌های تازه بگیرم و توی README بذارم.",
    duration_s: 7.8,
  },
];

export const DEMO_TRANSCRIPT: Record<UiLang, string> = {
  fa: "امروز می‌خوام دربارهٔ تایپ صوتی آفلاین صحبت کنم؛ صدا روی همین دستگاه به متن تبدیل می‌شه و هیچ‌جا ارسال نمی‌شه.",
  en: "Today I want to talk about offline voice typing — speech becomes text right on this device and is never sent anywhere.",
  ar: "اليوم أريد أن أتحدث عن الكتابة الصوتية دون اتصال؛ يتحول الكلام إلى نص على هذا الجهاز ولا يُرسل إلى أي مكان.",
};

/** Plausible-looking sample levels for a recording screenshot.
 *  Only ever rendered inside labelled demo mode. */
export const DEMO_LEVELS: number[] = [
  0.12, 0.3, 0.52, 0.38, 0.66, 0.84, 0.58, 0.34, 0.22, 0.44, 0.71, 0.9,
  0.63, 0.4, 0.26, 0.48, 0.77, 0.95, 0.68, 0.45, 0.3, 0.55, 0.8, 0.6,
  0.36, 0.2, 0.42, 0.69, 0.88, 0.57, 0.33, 0.5, 0.74, 0.92, 0.64, 0.41,
  0.24, 0.46, 0.7, 0.85, 0.59, 0.35, 0.21, 0.39, 0.62, 0.78, 0.53, 0.31,
];

export const DEMO_MEDIA = {
  path: "/home/user/Videos/interview.mkv",
  transcript:
    "به برنامهٔ امروز خوش آمدید. در این قسمت دربارهٔ آیندهٔ تایپ صوتی آفلاین و حریم خصوصی کاربر صحبت می‌کنیم.",
  cues: [
    { id: 1, start_ms: 0, end_ms: 3400, original: "به برنامهٔ امروز خوش آمدید.", translated: "Welcome to today's show.", speaker: null },
    { id: 2, start_ms: 3500, end_ms: 8200, original: "در این قسمت دربارهٔ آیندهٔ تایپ صوتی آفلاین صحبت می‌کنیم.", translated: "In this episode we talk about the future of offline voice typing.", speaker: null },
    { id: 3, start_ms: 8300, end_ms: 12400, original: "و اینکه چرا حریم خصوصی کاربر از همه‌چیز مهم‌تر است.", translated: "And why user privacy matters most of all.", speaker: null },
  ],
};

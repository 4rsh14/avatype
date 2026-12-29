import { useCallback, useEffect, useRef, useState, type DragEvent } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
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

/* ------------------------------------------------------------------ */
/* Media Studio + MCP settings (0.3.0).                                */
/* Labels live inline here (fa/en, same shape as src/i18n.ts) because  */
/* this change is scoped to App.tsx/styles.css; move them into        */
/* i18n.ts when that file is next touched.                             */
/* ------------------------------------------------------------------ */

const mediaStrings = {
  fa: {
    mediaTitle: "استودیو رسانه",
    mediaIntro:
      "یک فایل صوتی یا ویدیویی را روی همین دستگاه به متن و زیرنویس تبدیل کنید. فایل از دستگاه خارج نمی‌شود.",
    filePath: "مسیر کامل فایل",
    filePathPlaceholder: "/home/user/movie.mkv",
    dropHere: "فایل را اینجا رها کنید، یا مسیر کاملش را بالا بچسبانید",
    dropNoPath:
      "فقط نام فایل در دسترس بود؛ محیط وب‌ویو مسیر کامل را نمی‌دهد. لطفاً مسیر کامل فایل را دستی بچسبانید.",
    inspect: "بررسی فایل",
    inspecting: "در حال بررسی…",
    format: "قالب",
    duration: "مدت",
    size: "حجم",
    streams: "جریان‌ها",
    noStreams: "جریانی گزارش نشد.",
    streamAudio: "صدا",
    streamVideo: "ویدیو",
    streamSubtitle: "زیرنویس",
    streamOther: "دیگر",
    streamDefault: "پیش‌فرض",
    channels: "کانال",
    audioTrack: "ترک صوتی",
    audioTrackAuto: "خودکار (پیش‌فرض فایل)",
    inspectAgainHint: "مسیر عوض شده؛ برای انتخاب ترک صوتی دوباره بررسی کنید.",
    sourceLanguage: "زبان گفتار فایل",
    auto: "خودکار",
    persian: "فارسی",
    english: "English",
    customCode: "کد زبان دیگر…",
    customCodePlaceholder: "مثل ar یا de",
    modelPack: "پکیج مدل",
    packCurrent: "پکیج فعلی تایپ صوتی",
    packNotInstalled: "دانلود نشده",
    packHint:
      "اگر پکیج دانلود نشده باشد، اول از بخش پکیج مدل بالا دانلودش کنید؛ شروع کار ممکن است با خطا برگردد.",
    profile: "پروفایل زیرنویس",
    profileGeneral: "عمومی",
    profileMovie: "فیلم و سریال",
    profileEducation: "آموزشی",
    profileShortForm: "ویدیوی کوتاه",
    targetLanguage: "زبان مقصد ترجمه (اختیاری)",
    targetNone: "بدون ترجمه",
    translationProvider: "ارائه‌دهندهٔ ترجمه",
    providerNone: "هیچ‌کدام",
    providerMock: "آزمایشی (mock — ترجمهٔ واقعی نیست)",
    providerExternal: "سازگار با OpenAI (بیرونی)",
    translationNote:
      "ترجمهٔ بیرونی به‌صورت پیش‌فرض غیرفعال است و فقط اگر خودتان بیرون از این صفحه پیکربندی‌اش کرده باشید کار می‌کند. اینجا هیچ کلید API خواسته یا ذخیره نمی‌شود؛ اگر پیکربندی نشده باشد، کار با خطا برمی‌گردد و متن اصلی همچنان قابل استفاده است.",
    needTarget: "برای ترجمه، اول زبان مقصد را انتخاب کنید.",
    needPath: "اول مسیر کامل فایل را وارد کنید.",
    needLanguageCode: "کد زبان را وارد کنید (مثل fa یا en).",
    startTranscription: "شروع تبدیل به متن",
    starting: "در حال شروع…",
    cancelJob: "لغو کار",
    jobQueued: "در صف",
    jobRunning: "در حال انجام",
    jobSucceeded: "تمام شد ✓",
    jobFailed: "ناموفق",
    jobCancelled: "لغو شد",
    jobStage: "مرحله",
    progressUnknown: "پیشرفت دقیق در این مرحله معلوم نیست؛ درصدی ساخته نمی‌شود.",
    loadResult: "بارگذاری نتیجه",
    transcript: "متن کامل",
    copy: "کپی",
    cues: "خط‌های زیرنویس",
    cueStart: "شروع",
    cueEnd: "پایان",
    cueOriginal: "متن اصلی",
    cueTranslated: "ترجمه",
    cueSpeaker: "گوینده",
    cueTimeHint:
      "زمان‌ها را می‌توانید ویرایش کنید: به شکل mm:ss.mmm یا عدد میلی‌ثانیه. ویرایش‌ها فقط در خروجی همین صفحه اعمال می‌شوند.",
    noCues: "خط زیرنویسی برگردانده نشد.",
    videoPreview: "پیش‌نمایش ویدیو",
    videoFailed:
      "پخش ویدیو در این پنجره نشد؛ ممکن است پروتکل فایل (asset protocol) یا کدک ویدیو اجازه ندهد. زیرنویس و خروجی همچنان کار می‌کنند؛ فایل را در پخش‌کنندهٔ خودتان باز کنید.",
    exportTitle: "خروجی زیرنویس",
    exportFormat: "قالب خروجی",
    exportPath: "مسیر فایل خروجی",
    bilingual: "دوزبانه (اصلی + ترجمه، اگر ترجمه‌ای باشد)",
    exportButton: "نوشتن فایل زیرنویس",
    exporting: "در حال نوشتن…",
    exportedTo: "نوشته شد:",
    muxTitle: "چسباندن زیرنویس به ویدیو (mux)",
    muxIntro:
      "یک فایل ویدیویی تازه با زیرنویسِ جاسازی‌شده ساخته می‌شود؛ فایل اصلی دست نمی‌خورد. مسیر خروجی باید با فایل اصلی فرق داشته باشد.",
    muxSubtitlePath: "مسیر فایل زیرنویس",
    muxOutputPath: "مسیر ویدیوی خروجی",
    muxLanguage: "زبان زیرنویس",
    muxButton: "ساختن ویدیوی زیرنویس‌دار",
    muxConfirm: "مطمئنید؟ فایل خروجی ساخته می‌شود و اگر از قبل باشد ممکن است بازنویسی شود.",
    muxConfirmYes: "بله، بساز",
    muxCancel: "انصراف",
    muxing: "در حال ساختن…",
    muxedTo: "ساخته شد:",
    muxSamePath: "مسیر خروجی نباید همان فایل اصلی باشد.",
    megabytes: "مگابایت",
    kilobytes: "کیلوبایت",
    bytes: "بایت",
    mcpTitle: "سرور MCP (اختیاری)",
    mcpIntro:
      "آواتایپ می‌تواند به‌عنوان یک سرور MCP محلی برای ابزارهای هوش مصنوعی روی همین دستگاه کار کند. این قابلیت اختیاری و به‌صورت پیش‌فرض خاموش است: هیچ سرویس پس‌زمینه یا شنوندهٔ شبکه‌ای اجرا نمی‌شود؛ برنامهٔ مشتری (مثل ویرایشگر یا دستیار شما) خودش فایل اجرایی را با STDIO اجرا و متوقف می‌کند.",
    mcpExecutable: "فایل اجرایی",
    mcpExists: "موجود است ✓",
    mcpMissing: "پیدا نشد — در این ساخت در دسترس نیست",
    mcpUnknownPath: "مسیر گزارش نشد",
    mcpSnippet: "پیکربندی نمونه برای برنامهٔ مشتری",
    mcpCopy: "کپی پیکربندی",
    mcpCopied: "کپی شد ✓",
    mcpCopyFailed: "کپی خودکار نشد؛ متن را دستی انتخاب و کپی کنید.",
    mcpHowTo:
      "این متن را خودتان در پیکربندی MCP برنامهٔ مشتری‌تان بچسبانید. آواتایپ پیکربندی هیچ برنامهٔ دیگری را ویرایش نمی‌کند و تا وقتی مشتری آن را اجرا نکند، چیزی در حال اجرا نیست.",
    mcpRemove:
      "برای حذف: همان ورودی آواتایپ را از پیکربندی برنامهٔ مشتری پاک کنید. چیزی برای خاموش کردن در پس‌زمینه وجود ندارد.",
    mcpRefresh: "بررسی دوباره",
    mcpLoading: "در حال بررسی وضعیت…",
    mcpNotes: "یادداشت وضعیت",
  },
  en: {
    mediaTitle: "Media Studio",
    mediaIntro:
      "Turn an audio or video file into a transcript and subtitles on this device. The file never leaves your device.",
    filePath: "Full file path",
    filePathPlaceholder: "/home/user/movie.mkv",
    dropHere: "Drop a file here, or paste its full path above",
    dropNoPath:
      "Only the file name was available; the webview does not expose full paths. Please paste the full path yourself.",
    inspect: "Inspect file",
    inspecting: "Inspecting…",
    format: "Format",
    duration: "Duration",
    size: "Size",
    streams: "Streams",
    noStreams: "No streams reported.",
    streamAudio: "Audio",
    streamVideo: "Video",
    streamSubtitle: "Subtitle",
    streamOther: "Other",
    streamDefault: "default",
    channels: "ch",
    audioTrack: "Audio track",
    audioTrackAuto: "Auto (file default)",
    inspectAgainHint: "Path changed; inspect again to choose an audio track.",
    sourceLanguage: "Spoken language in file",
    auto: "Auto",
    persian: "فارسی",
    english: "English",
    customCode: "Other language code…",
    customCodePlaceholder: "e.g. ar or de",
    modelPack: "Model pack",
    packCurrent: "Current voice-typing pack",
    packNotInstalled: "not downloaded",
    packHint:
      "If the pack is not downloaded, download it in the model-pack section above first; starting may otherwise fail.",
    profile: "Subtitle profile",
    profileGeneral: "General",
    profileMovie: "Movie / series",
    profileEducation: "Education",
    profileShortForm: "Short-form video",
    targetLanguage: "Translation target language (optional)",
    targetNone: "No translation",
    translationProvider: "Translation provider",
    providerNone: "None",
    providerMock: "Mock (placeholder — not a real translation)",
    providerExternal: "OpenAI-compatible (external)",
    translationNote:
      "External translation is disabled by default and only works if you configured it yourself outside this screen. No API key is asked for or stored here; if it is not configured, the job will fail and the original transcript remains usable.",
    needTarget: "Choose a target language first to translate.",
    needPath: "Enter the full file path first.",
    needLanguageCode: "Enter a language code (e.g. fa or en).",
    startTranscription: "Start transcription",
    starting: "Starting…",
    cancelJob: "Cancel job",
    jobQueued: "Queued",
    jobRunning: "Running",
    jobSucceeded: "Done ✓",
    jobFailed: "Failed",
    jobCancelled: "Cancelled",
    jobStage: "Stage",
    progressUnknown: "Exact progress is not known for this stage; no percentage is invented.",
    loadResult: "Load result",
    transcript: "Full transcript",
    copy: "Copy",
    cues: "Subtitle cues",
    cueStart: "Start",
    cueEnd: "End",
    cueOriginal: "Original text",
    cueTranslated: "Translation",
    cueSpeaker: "Speaker",
    cueTimeHint:
      "Times are editable as mm:ss.mmm or a millisecond number. Edits apply to exports from this screen only.",
    noCues: "No subtitle cues were returned.",
    videoPreview: "Video preview",
    videoFailed:
      "Video playback did not work in this window; the asset protocol scope or the video codec may block it. Subtitles and export still work; open the file in your own player.",
    exportTitle: "Export subtitles",
    exportFormat: "Export format",
    exportPath: "Output file path",
    bilingual: "Bilingual (original + translation, when a translation exists)",
    exportButton: "Write subtitle file",
    exporting: "Writing…",
    exportedTo: "Written to:",
    muxTitle: "Embed subtitles into video (mux)",
    muxIntro:
      "Creates a new video file with the subtitle embedded; the original file is untouched. The output path must differ from the input file.",
    muxSubtitlePath: "Subtitle file path",
    muxOutputPath: "Output video path",
    muxLanguage: "Subtitle language",
    muxButton: "Create subtitled video",
    muxConfirm: "Are you sure? The output file will be created and may overwrite an existing file.",
    muxConfirmYes: "Yes, create it",
    muxCancel: "Cancel",
    muxing: "Creating…",
    muxedTo: "Created:",
    muxSamePath: "The output path must not be the input file itself.",
    megabytes: "MB",
    kilobytes: "KB",
    bytes: "B",
    mcpTitle: "MCP server (optional)",
    mcpIntro:
      "AvaType can act as a local MCP server for AI tools on this device. It is optional and off by default: no background daemon or network listener runs; your client app (editor or assistant) launches the executable itself over STDIO and stops it.",
    mcpExecutable: "Executable",
    mcpExists: "present ✓",
    mcpMissing: "not found — not available in this build",
    mcpUnknownPath: "No path reported",
    mcpSnippet: "Example configuration for your client app",
    mcpCopy: "Copy configuration",
    mcpCopied: "Copied ✓",
    mcpCopyFailed: "Automatic copy failed; select the text and copy it manually.",
    mcpHowTo:
      "Paste this into your client app's MCP configuration yourself. AvaType never edits another app's configuration, and nothing runs until the client launches it.",
    mcpRemove:
      "To remove it: delete the AvaType entry from your client app's configuration. There is no background service to stop.",
    mcpRefresh: "Check again",
    mcpLoading: "Checking status…",
    mcpNotes: "Status notes",
  },
} as const;

type MediaStrings = { [K in keyof (typeof mediaStrings)["fa"]]: string };

interface MediaStreamInfo {
  index: number;
  kind: "audio" | "video" | "subtitle" | "other";
  codec: string | null;
  language: string | null;
  title: string | null;
  channels: number | null;
  sample_rate: number | null;
  width: number | null;
  height: number | null;
  is_default: boolean;
}

interface MediaInfo {
  path: string;
  format_name: string | null;
  duration_ms: number | null;
  size_bytes: number;
  streams: MediaStreamInfo[];
}

type JobStatusKind = "queued" | "running" | "succeeded" | "failed" | "cancelled";

interface MediaJobStatus {
  id: string;
  kind: string;
  status: JobStatusKind;
  stage: string;
  progress: number | null;
  error: string | null;
}

interface SubtitleCue {
  id: number | string;
  start_ms: number;
  end_ms: number;
  original: string;
  translated: string | null;
  speaker: string | null;
}

interface MediaJobResult {
  transcript: string;
  language: string;
  cues: SubtitleCue[];
}

interface McpStatus {
  executable_path: string | null;
  exists: boolean;
  config_snippet: string;
  notes: string;
}

function formatClock(ms: number): string {
  const total = Math.max(0, Math.round(ms));
  const h = Math.floor(total / 3_600_000);
  const min = Math.floor((total % 3_600_000) / 60_000);
  const sec = Math.floor((total % 60_000) / 1000);
  const milli = total % 1000;
  const mm = h > 0 ? String(min).padStart(2, "0") : String(min);
  const ss = String(sec).padStart(2, "0");
  const base = h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
  return `${base}.${String(milli).padStart(3, "0")}`;
}

/** Accepts a plain millisecond number or [hh:]mm:ss[.mmm]. */
function parseClock(text: string): number | null {
  const s = text.trim();
  if (/^\d+$/.test(s)) return Number(s);
  const match = /^(?:(\d+):)?(\d{1,2}):(\d{1,2})(?:[.,](\d{1,3}))?$/.exec(s);
  if (!match) return null;
  const [, h, min, sec, milli] = match;
  return (
    Number(h ?? 0) * 3_600_000 +
    Number(min) * 60_000 +
    Number(sec) * 1000 +
    Number((milli ?? "0").padEnd(3, "0"))
  );
}

function formatBytes(bytes: number, m: MediaStrings): string {
  if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(1)} ${m.megabytes}`;
  if (bytes >= 1e3) return `${(bytes / 1e3).toFixed(1)} ${m.kilobytes}`;
  return `${bytes} ${m.bytes}`;
}

function deriveOutputPath(path: string, suffix: string): string {
  const slash = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  const dot = path.lastIndexOf(".");
  const stem = dot > slash ? path.slice(0, dot) : path;
  return `${stem}${suffix}`;
}

const VIDEO_EXTENSIONS = [".mp4", ".m4v", ".mov", ".webm", ".mkv", ".avi"];

function looksLikeVideo(path: string): boolean {
  const lower = path.toLowerCase();
  return VIDEO_EXTENSIONS.some((ext) => lower.endsWith(ext));
}

function CueTimeInput({
  value,
  label,
  onCommit,
}: {
  value: number;
  label: string;
  onCommit: (ms: number) => void;
}) {
  const [text, setText] = useState(() => formatClock(value));
  return (
    <input
      className="cue-time"
      value={text}
      dir="ltr"
      aria-label={label}
      onChange={(e) => setText(e.target.value)}
      onBlur={() => {
        const parsed = parseClock(text);
        if (parsed === null) {
          setText(formatClock(value));
        } else {
          onCommit(parsed);
          setText(formatClock(parsed));
        }
      }}
      onKeyDown={(e) => {
        if (e.key === "Enter") (e.target as HTMLInputElement).blur();
      }}
    />
  );
}

function MediaStudio({
  uiLang,
  packs,
  currentPackId,
}: {
  uiLang: UiLang;
  packs: PackInfo[];
  currentPackId: string;
}) {
  const m = mediaStrings[uiLang];
  const [path, setPath] = useState("");
  const [dragging, setDragging] = useState(false);
  const [dropWarning, setDropWarning] = useState<string | null>(null);
  const [info, setInfo] = useState<MediaInfo | null>(null);
  const [inspecting, setInspecting] = useState(false);
  const [audioTrack, setAudioTrack] = useState("");
  const [sourceSel, setSourceSel] = useState("auto");
  const [sourceCode, setSourceCode] = useState("");
  const [packSel, setPackSel] = useState("");
  const [profile, setProfile] = useState("general");
  const [targetSel, setTargetSel] = useState("");
  const [targetCode, setTargetCode] = useState("");
  const [provider, setProvider] = useState("none");
  const [job, setJob] = useState<MediaJobStatus | null>(null);
  const [starting, setStarting] = useState(false);
  const [pollingStopped, setPollingStopped] = useState(false);
  const [result, setResult] = useState<MediaJobResult | null>(null);
  const [cues, setCues] = useState<SubtitleCue[]>([]);
  const [mediaError, setMediaError] = useState<string | null>(null);
  const [actionMsg, setActionMsg] = useState<string | null>(null);
  const [exportFormat, setExportFormat] = useState("srt");
  const [exportPath, setExportPath] = useState("");
  const [bilingual, setBilingual] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [muxSubtitlePath, setMuxSubtitlePath] = useState("");
  const [muxOutputPath, setMuxOutputPath] = useState("");
  const [muxLanguage, setMuxLanguage] = useState("fa");
  const [muxConfirm, setMuxConfirm] = useState(false);
  const [muxing, setMuxing] = useState(false);
  const [videoFailed, setVideoFailed] = useState(false);
  const resultFetchedFor = useRef<string | null>(null);

  const trimmedPath = path.trim();
  const pathMatchesInfo = info !== null && info.path === trimmedPath;
  const audioStreams = info?.streams.filter((s) => s.kind === "audio") ?? [];
  const jobActive = job?.status === "queued" || job?.status === "running";
  const activeJobId = jobActive && job ? job.id : null;

  const loadResult = useCallback(async (jobId: string) => {
    const res = await invoke<MediaJobResult>("media_job_result", { jobId });
    setResult(res);
    setCues(res.cues);
    setVideoFailed(false);
  }, []);

  // Poll real job status while a job is active; progress is shown
  // only when the backend reports a number (never invented here).
  useEffect(() => {
    if (!activeJobId || pollingStopped) return;
    let cancelled = false;
    const tick = async () => {
      try {
        const status = await invoke<MediaJobStatus>("media_job_status", {
          jobId: activeJobId,
        });
        if (cancelled) return;
        setJob(status);
        if (status.status === "succeeded" && resultFetchedFor.current !== status.id) {
          resultFetchedFor.current = status.id;
          await loadResult(status.id);
        }
      } catch (e) {
        if (!cancelled) {
          setMediaError(String(e));
          setPollingStopped(true);
        }
      }
    };
    tick();
    const timer = setInterval(tick, 900);
    return () => {
      cancelled = true;
      clearInterval(timer);
    };
  }, [activeJobId, pollingStopped, loadResult]);

  const onDrop = (e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setDragging(false);
    const file = e.dataTransfer.files?.[0];
    if (!file) return;
    // Tauri's webview usually hides full paths; some builds expose
    // a non-standard `path` on File. Use it when present, else be
    // honest and ask for the pasted path.
    const fullPath = (file as File & { path?: string }).path;
    if (fullPath) {
      setPath(fullPath);
      setDropWarning(null);
    } else {
      setPath(file.name);
      setDropWarning(m.dropNoPath);
    }
  };

  const inspect = async () => {
    if (!trimmedPath) {
      setMediaError(m.needPath);
      return;
    }
    setMediaError(null);
    setActionMsg(null);
    setInspecting(true);
    try {
      const res = await invoke<MediaInfo>("media_inspect", { path: trimmedPath });
      setInfo(res);
      setAudioTrack("");
      setJob(null);
      setResult(null);
      setCues([]);
      resultFetchedFor.current = null;
      setVideoFailed(false);
      if (!exportPath) setExportPath(deriveOutputPath(res.path, `.${exportFormat}`));
      if (!muxOutputPath) {
        const ext = VIDEO_EXTENSIONS.find((e) => res.path.toLowerCase().endsWith(e));
        setMuxOutputPath(deriveOutputPath(res.path, `.subtitled${ext ?? ".mkv"}`));
      }
    } catch (e) {
      setMediaError(String(e));
    } finally {
      setInspecting(false);
    }
  };

  const start = async () => {
    if (!trimmedPath) {
      setMediaError(m.needPath);
      return;
    }
    const language = sourceSel === "custom" ? sourceCode.trim() : sourceSel;
    if (!language) {
      setMediaError(m.needLanguageCode);
      return;
    }
    const targetLanguage =
      targetSel === "" ? null : targetSel === "custom" ? targetCode.trim() || null : targetSel;
    if (provider !== "none" && !targetLanguage) {
      setMediaError(m.needTarget);
      return;
    }
    setMediaError(null);
    setActionMsg(null);
    setStarting(true);
    setPollingStopped(false);
    setResult(null);
    setCues([]);
    resultFetchedFor.current = null;
    try {
      const { job_id } = await invoke<{ job_id: string }>("media_start_transcription", {
        path: trimmedPath,
        // A track picked for a different file must not leak into
        // this job; fall back to the file default instead.
        audioTrack: pathMatchesInfo && audioTrack !== "" ? Number(audioTrack) : null,
        language,
        packId: packSel || currentPackId || null,
        profile,
        targetLanguage,
        translationProvider: provider,
      });
      setJob({
        id: job_id,
        kind: "transcription",
        status: "queued",
        stage: "",
        progress: null,
        error: null,
      });
    } catch (e) {
      setMediaError(String(e));
    } finally {
      setStarting(false);
    }
  };

  const cancelJob = async () => {
    if (!job) return;
    try {
      setJob(await invoke<MediaJobStatus>("media_cancel_job", { jobId: job.id }));
    } catch (e) {
      setMediaError(String(e));
    }
  };

  const patchCue = (index: number, patch: Partial<SubtitleCue>) =>
    setCues((prev) => prev.map((c, i) => (i === index ? { ...c, ...patch } : c)));

  const changeExportFormat = (format: string) => {
    setExportFormat(format);
    setExportPath((prev) =>
      /\.(srt|vtt|txt|json)$/i.test(prev) ? deriveOutputPath(prev, `.${format}`) : prev,
    );
  };

  const exportSubtitles = async () => {
    if (!exportPath.trim()) {
      setMediaError(m.needPath);
      return;
    }
    setMediaError(null);
    setExporting(true);
    try {
      const res = await invoke<{ output_path: string }>("media_export_subtitles", {
        cues,
        format: exportFormat,
        outputPath: exportPath.trim(),
        bilingual,
      });
      setActionMsg(`${m.exportedTo} ${res.output_path}`);
      if (!muxSubtitlePath) setMuxSubtitlePath(res.output_path);
    } catch (e) {
      setMediaError(String(e));
    } finally {
      setExporting(false);
    }
  };

  const muxSubtitles = async () => {
    if (!trimmedPath || !muxSubtitlePath.trim() || !muxOutputPath.trim()) {
      setMediaError(m.needPath);
      return;
    }
    if (muxOutputPath.trim() === trimmedPath) {
      setMediaError(m.muxSamePath);
      return;
    }
    setMediaError(null);
    setMuxing(true);
    try {
      const res = await invoke<{ output_path: string }>("media_mux_subtitles", {
        inputPath: trimmedPath,
        subtitlePath: muxSubtitlePath.trim(),
        outputPath: muxOutputPath.trim(),
        language: muxLanguage.trim() || "fa",
      });
      setActionMsg(`${m.muxedTo} ${res.output_path}`);
      setMuxConfirm(false);
    } catch (e) {
      setMediaError(String(e));
    } finally {
      setMuxing(false);
    }
  };

  const streamKindLabel = (kind: MediaStreamInfo["kind"]) =>
    kind === "audio"
      ? m.streamAudio
      : kind === "video"
        ? m.streamVideo
        : kind === "subtitle"
          ? m.streamSubtitle
          : m.streamOther;

  const streamDetail = (s: MediaStreamInfo): string => {
    const parts: string[] = [];
    if (s.codec) parts.push(s.codec);
    if (s.language) parts.push(s.language);
    if (s.title) parts.push(s.title);
    if (s.channels) parts.push(`${s.channels} ${m.channels}`);
    if (s.sample_rate) parts.push(`${s.sample_rate} Hz`);
    if (s.width && s.height) parts.push(`${s.width}×${s.height}`);
    if (s.is_default) parts.push(m.streamDefault);
    return parts.join(" · ");
  };

  const jobStatusLabel = (status: JobStatusKind) =>
    status === "queued"
      ? m.jobQueued
      : status === "running"
        ? m.jobRunning
        : status === "succeeded"
          ? m.jobSucceeded
          : status === "failed"
            ? m.jobFailed
            : m.jobCancelled;

  const videoPath = info?.path ?? trimmedPath;

  return (
    <section className="card">
      <h2>{m.mediaTitle}</h2>
      <p className="hint">{m.mediaIntro}</p>

      <label className="field">
        {m.filePath}
        <input
          value={path}
          onChange={(e) => setPath(e.target.value)}
          placeholder={m.filePathPlaceholder}
          dir="ltr"
        />
      </label>
      <div
        className={dragging ? "media-drop dragging" : "media-drop"}
        onDragOver={(e) => {
          e.preventDefault();
          setDragging(true);
        }}
        onDragLeave={() => setDragging(false)}
        onDrop={onDrop}
      >
        {m.dropHere}
      </div>
      {dropWarning && <p className="hint">{dropWarning}</p>}
      <div className="row">
        <button className="ghost" onClick={inspect} disabled={inspecting || !trimmedPath}>
          {inspecting ? m.inspecting : m.inspect}
        </button>
      </div>

      {info && (
        <div className="media-info">
          <p className="hint" dir="auto">
            {m.format}: <span dir="ltr">{info.format_name ?? "—"}</span>
            {" · "}
            {m.duration}:{" "}
            <span dir="ltr">
              {info.duration_ms !== null ? formatClock(info.duration_ms) : "—"}
            </span>
            {" · "}
            {m.size}: {formatBytes(info.size_bytes, m)}
          </p>
          <h3>{m.streams}</h3>
          {info.streams.length === 0 ? (
            <p className="hint">{m.noStreams}</p>
          ) : (
            <ul className="stream-list">
              {info.streams.map((s) => (
                <li key={s.index} className="stream-row">
                  <span className="badge">
                    #{s.index} {streamKindLabel(s.kind)}
                  </span>
                  <span dir="auto">{streamDetail(s) || "—"}</span>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      {info && !pathMatchesInfo && <p className="hint">{m.inspectAgainHint}</p>}

      <div className="grid2">
        <label className="field">
          {m.audioTrack}
          <select
            value={audioTrack}
            onChange={(e) => setAudioTrack(e.target.value)}
            disabled={!pathMatchesInfo || audioStreams.length === 0}
          >
            <option value="">{m.audioTrackAuto}</option>
            {audioStreams.map((s) => (
              <option key={s.index} value={s.index}>
                #{s.index}
                {streamDetail(s) ? ` — ${streamDetail(s)}` : ""}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          {m.sourceLanguage}
          <select value={sourceSel} onChange={(e) => setSourceSel(e.target.value)}>
            <option value="auto">{m.auto}</option>
            <option value="fa">{m.persian}</option>
            <option value="en">{m.english}</option>
            <option value="custom">{m.customCode}</option>
          </select>
        </label>
        {sourceSel === "custom" && (
          <label className="field">
            {m.customCode}
            <input
              value={sourceCode}
              onChange={(e) => setSourceCode(e.target.value)}
              placeholder={m.customCodePlaceholder}
              dir="ltr"
            />
          </label>
        )}
        <label className="field">
          {m.modelPack}
          <select value={packSel} onChange={(e) => setPackSel(e.target.value)}>
            <option value="">{m.packCurrent}</option>
            {packs.map((p) => (
              <option key={p.id} value={p.id}>
                {packTitle(p, uiLang)}
                {p.installed ? "" : ` (${m.packNotInstalled})`}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          {m.profile}
          <select value={profile} onChange={(e) => setProfile(e.target.value)}>
            <option value="general">{m.profileGeneral}</option>
            <option value="movie">{m.profileMovie}</option>
            <option value="education">{m.profileEducation}</option>
            <option value="short_form">{m.profileShortForm}</option>
          </select>
        </label>
        <label className="field">
          {m.targetLanguage}
          <select value={targetSel} onChange={(e) => setTargetSel(e.target.value)}>
            <option value="">{m.targetNone}</option>
            <option value="fa">{m.persian}</option>
            <option value="en">{m.english}</option>
            <option value="custom">{m.customCode}</option>
          </select>
        </label>
        {targetSel === "custom" && (
          <label className="field">
            {m.customCode}
            <input
              value={targetCode}
              onChange={(e) => setTargetCode(e.target.value)}
              placeholder={m.customCodePlaceholder}
              dir="ltr"
            />
          </label>
        )}
        <label className="field">
          {m.translationProvider}
          <select value={provider} onChange={(e) => setProvider(e.target.value)}>
            <option value="none">{m.providerNone}</option>
            <option value="mock">{m.providerMock}</option>
            <option value="openai_compatible">{m.providerExternal}</option>
          </select>
        </label>
      </div>
      <p className="hint">{m.packHint}</p>
      <p className="hint">{m.translationNote}</p>

      <div className="row">
        <button onClick={start} disabled={starting || jobActive || !trimmedPath}>
          {starting ? m.starting : m.startTranscription}
        </button>
        {jobActive && (
          <button className="ghost" onClick={cancelJob}>
            {m.cancelJob}
          </button>
        )}
      </div>

      {job && (
        <div className="media-job">
          <p className="hint" dir="auto">
            {jobStatusLabel(job.status)}
            {job.stage ? ` · ${m.jobStage}: ${job.stage}` : ""}
            {job.progress !== null
              ? ` · ${Math.round(Math.max(0, Math.min(1, job.progress)) * 100)}%`
              : ""}
          </p>
          {jobActive &&
            (job.progress !== null ? (
              <div
                className="bar"
                role="progressbar"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={Math.round(Math.max(0, Math.min(1, job.progress)) * 100)}
              >
                <div
                  style={{
                    width: `${Math.max(0, Math.min(1, job.progress)) * 100}%`,
                  }}
                />
              </div>
            ) : (
              <>
                <div className="bar indeterminate" role="progressbar" aria-label={jobStatusLabel(job.status)}>
                  <div />
                </div>
                <p className="hint">{m.progressUnknown}</p>
              </>
            ))}
          {job.error && <p className="error">{job.error}</p>}
          {job.status === "succeeded" && !result && (
            <button
              className="ghost"
              onClick={() =>
                loadResult(job.id).catch((e) => setMediaError(String(e)))
              }
            >
              {m.loadResult}
            </button>
          )}
        </div>
      )}

      {result && (
        <>
          {looksLikeVideo(videoPath) &&
            (videoFailed ? (
              <p className="hint">{m.videoFailed}</p>
            ) : (
              <div className="field">
                <span>{m.videoPreview}</span>
                <video
                  key={videoPath}
                  className="media-video"
                  src={convertFileSrc(videoPath)}
                  controls
                  preload="metadata"
                  onError={() => setVideoFailed(true)}
                />
              </div>
            ))}
          <h3>{m.transcript}</h3>
          <div className="transcript" dir="auto">
            {result.transcript || "…"}
          </div>
          {result.transcript && (
            <div className="row">
              <button
                className="ghost"
                onClick={() => navigator.clipboard.writeText(result.transcript)}
              >
                {m.copy}
              </button>
            </div>
          )}

          <h3>{m.cues}</h3>
          <p className="hint">{m.cueTimeHint}</p>
          {cues.length === 0 ? (
            <p className="hint">{m.noCues}</p>
          ) : (
            <div className="cue-table-wrap">
              <table className="cue-table">
                <thead>
                  <tr>
                    <th>{m.cueStart}</th>
                    <th>{m.cueEnd}</th>
                    <th>{m.cueSpeaker}</th>
                    <th>{m.cueOriginal}</th>
                    <th>{m.cueTranslated}</th>
                  </tr>
                </thead>
                <tbody>
                  {cues.map((cue, i) => (
                    <tr key={String(cue.id)}>
                      <td>
                        <CueTimeInput
                          key={`start-${cue.start_ms}`}
                          value={cue.start_ms}
                          label={m.cueStart}
                          onCommit={(ms) => patchCue(i, { start_ms: ms })}
                        />
                      </td>
                      <td>
                        <CueTimeInput
                          key={`end-${cue.end_ms}`}
                          value={cue.end_ms}
                          label={m.cueEnd}
                          onCommit={(ms) => patchCue(i, { end_ms: ms })}
                        />
                      </td>
                      <td dir="auto">{cue.speaker ?? "—"}</td>
                      <td>
                        <textarea
                          className="cue-text"
                          value={cue.original}
                          dir="auto"
                          rows={2}
                          aria-label={m.cueOriginal}
                          onChange={(e) => patchCue(i, { original: e.target.value })}
                        />
                      </td>
                      <td>
                        <textarea
                          className="cue-text"
                          value={cue.translated ?? ""}
                          dir="auto"
                          rows={2}
                          aria-label={m.cueTranslated}
                          onChange={(e) =>
                            patchCue(i, { translated: e.target.value || null })
                          }
                        />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          <h3>{m.exportTitle}</h3>
          <div className="grid2">
            <label className="field">
              {m.exportFormat}
              <select
                value={exportFormat}
                onChange={(e) => changeExportFormat(e.target.value)}
              >
                <option value="srt">SRT</option>
                <option value="vtt">WebVTT</option>
                <option value="txt">TXT</option>
                <option value="json">JSON</option>
              </select>
            </label>
            <label className="field">
              {m.exportPath}
              <input
                value={exportPath}
                onChange={(e) => setExportPath(e.target.value)}
                dir="ltr"
              />
            </label>
          </div>
          <label className="check">
            <input
              type="checkbox"
              checked={bilingual}
              onChange={(e) => setBilingual(e.target.checked)}
            />
            {m.bilingual}
          </label>
          <div className="row">
            <button onClick={exportSubtitles} disabled={exporting || !exportPath.trim()}>
              {exporting ? m.exporting : m.exportButton}
            </button>
          </div>

          <h3>{m.muxTitle}</h3>
          <p className="hint">{m.muxIntro}</p>
          <label className="field">
            {m.muxSubtitlePath}
            <input
              value={muxSubtitlePath}
              onChange={(e) => {
                setMuxSubtitlePath(e.target.value);
                setMuxConfirm(false);
              }}
              dir="ltr"
            />
          </label>
          <label className="field">
            {m.muxOutputPath}
            <input
              value={muxOutputPath}
              onChange={(e) => {
                setMuxOutputPath(e.target.value);
                setMuxConfirm(false);
              }}
              dir="ltr"
            />
          </label>
          <label className="field">
            {m.muxLanguage}
            <input
              value={muxLanguage}
              onChange={(e) => setMuxLanguage(e.target.value)}
              dir="ltr"
            />
          </label>
          {muxConfirm ? (
            <>
              <p className="hint">{m.muxConfirm}</p>
              <div className="row">
                <button onClick={muxSubtitles} disabled={muxing}>
                  {muxing ? m.muxing : m.muxConfirmYes}
                </button>
                <button className="ghost" onClick={() => setMuxConfirm(false)}>
                  {m.muxCancel}
                </button>
              </div>
            </>
          ) : (
            <div className="row">
              <button
                className="ghost"
                onClick={() => setMuxConfirm(true)}
                disabled={!muxSubtitlePath.trim() || !muxOutputPath.trim()}
              >
                {m.muxButton}
              </button>
            </div>
          )}
        </>
      )}

      {actionMsg && (
        <p className="hint" dir="auto">
          {actionMsg}
        </p>
      )}
      {mediaError && <p className="error">{mediaError}</p>}
    </section>
  );
}

function McpSettings({ uiLang }: { uiLang: UiLang }) {
  const m = mediaStrings[uiLang];
  const [status, setStatus] = useState<McpStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [copyMsg, setCopyMsg] = useState<string | null>(null);
  const snippetRef = useRef<HTMLTextAreaElement | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      setStatus(await invoke<McpStatus>("mcp_status"));
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const copySnippet = async () => {
    if (!status) return;
    try {
      await navigator.clipboard.writeText(status.config_snippet);
      setCopyMsg(m.mcpCopied);
    } catch {
      snippetRef.current?.select();
      setCopyMsg(m.mcpCopyFailed);
    }
  };

  return (
    <section className="card">
      <h2>{m.mcpTitle}</h2>
      <p className="hint">{m.mcpIntro}</p>
      {loading && !status ? (
        <p className="hint">{m.mcpLoading}</p>
      ) : status ? (
        <>
          <p className="hint" dir="auto">
            {m.mcpExecutable}:{" "}
            <span dir="ltr">{status.executable_path ?? m.mcpUnknownPath}</span>
            {" · "}
            {status.exists ? m.mcpExists : m.mcpMissing}
          </p>
          <label className="field">
            {m.mcpSnippet}
            <textarea
              ref={snippetRef}
              className="code-block"
              value={status.config_snippet}
              readOnly
              rows={8}
              dir="ltr"
            />
          </label>
          <div className="row">
            <button className="ghost" onClick={copySnippet}>
              {m.mcpCopy}
            </button>
            <button className="ghost" onClick={load} disabled={loading}>
              {m.mcpRefresh}
            </button>
          </div>
          {copyMsg && <p className="hint">{copyMsg}</p>}
          {status.notes && (
            <p className="hint" dir="auto">
              {m.mcpNotes}: {status.notes}
            </p>
          )}
        </>
      ) : null}
      <p className="hint">{m.mcpHowTo}</p>
      <p className="hint">{m.mcpRemove}</p>
      {error && <p className="error">{error}</p>}
    </section>
  );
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

      <MediaStudio uiLang={uiLang} packs={packs} currentPackId={packId} />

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

      <McpSettings uiLang={uiLang} />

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

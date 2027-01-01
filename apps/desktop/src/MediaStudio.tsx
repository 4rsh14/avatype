// Media Studio + MCP settings (0.3.0 features, redesigned shell in
// 0.4.0). All labels come from src/locales/* via strings[uiLang];
// backend contracts (media_* / mcp_status commands) are unchanged.
import { useCallback, useEffect, useRef, useState, type DragEvent } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { DEMO_MEDIA } from "./demo";
import { strings, type Strings, type UiLang } from "./i18n";
import { packTitle } from "./packs";
import { loadPrefs, savePrefs } from "./prefs";
import type { PackInfo } from "./types";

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

function formatBytes(bytes: number, m: Strings): string {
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

export function MediaStudio({
  uiLang,
  packs,
  currentPackId,
  demo = false,
}: {
  uiLang: UiLang;
  packs: PackInfo[];
  currentPackId: string;
  demo?: boolean;
}) {
  const m = strings[uiLang];
  const [path, setPath] = useState(demo ? DEMO_MEDIA.path : "");
  const [dragging, setDragging] = useState(false);
  const [dropWarning, setDropWarning] = useState<string | null>(null);
  const [info, setInfo] = useState<MediaInfo | null>(
    demo
      ? { path: DEMO_MEDIA.path, format_name: "matroska,webm", duration_ms: 754_000, size_bytes: 412_000_000,
          streams: [
            { index: 0, kind: "video", codec: "h264", language: null, title: null, channels: null, sample_rate: null, width: 1920, height: 1080, is_default: true },
            { index: 1, kind: "audio", codec: "aac", language: "fa", title: null, channels: 2, sample_rate: 48000, width: null, height: null, is_default: true },
          ] }
      : null,
  );
  const [inspecting, setInspecting] = useState(false);
  const [audioTrack, setAudioTrack] = useState("");
  const [sourceSel, setSourceSel] = useState("auto");
  const [sourceCode, setSourceCode] = useState("");
  const [packSel, setPackSel] = useState("");
  const [profile, setProfile] = useState("general");
  const [targetSel, setTargetSel] = useState("");
  const [targetCode, setTargetCode] = useState("");
  const [provider, setProvider] = useState("none");
  // External translation config: endpoint/model/env-var NAME are
  // persisted in prefs (never the API key); consent is per job and
  // starts unchecked every time.
  const [translationEndpoint, setTranslationEndpoint] = useState(
    () => loadPrefs().prefs.translationEndpoint,
  );
  const [translationModel, setTranslationModel] = useState(
    () => loadPrefs().prefs.translationModel,
  );
  const [translationApiKeyEnv, setTranslationApiKeyEnv] = useState(
    () => loadPrefs().prefs.translationApiKeyEnv,
  );
  const [translationConsent, setTranslationConsent] = useState(false);
  const [job, setJob] = useState<MediaJobStatus | null>(null);
  const [starting, setStarting] = useState(false);
  const [pollingStopped, setPollingStopped] = useState(false);
  const [result, setResult] = useState<MediaJobResult | null>(demo ? { transcript: DEMO_MEDIA.transcript, language: "fa", cues: DEMO_MEDIA.cues } : null);
  const [cues, setCues] = useState<SubtitleCue[]>(demo ? DEMO_MEDIA.cues : []);
  const [mediaError, setMediaError] = useState<string | null>(null);
  const [actionMsg, setActionMsg] = useState<string | null>(null);
  const [exportFormat, setExportFormat] = useState("srt");
  const [exportPath, setExportPath] = useState(demo ? "/home/user/Videos/interview.srt" : "");
  const [bilingual, setBilingual] = useState(false);
  const [exporting, setExporting] = useState(false);
  // Path the backend reported as already existing; overwrite is
  // only sent after the user confirms for exactly this path.
  const [exportOverwritePath, setExportOverwritePath] = useState<string | null>(null);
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
    if (demo) { setActionMsg(m.demoNote); return; }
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
    if (demo) { setActionMsg(m.demoNote); return; }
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
    if (provider === "openai_compatible") {
      if (!translationEndpoint.trim() || !translationModel.trim()) {
        setMediaError(m.needTranslationConfig);
        return;
      }
      if (!translationConsent) {
        setMediaError(m.needTranslationConsent);
        return;
      }
      // Persist the non-secret config for next time.
      const prefs = loadPrefs().prefs;
      savePrefs({
        ...prefs,
        translationEndpoint: translationEndpoint.trim(),
        translationModel: translationModel.trim(),
        translationApiKeyEnv: translationApiKeyEnv.trim(),
      });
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
        translationEndpoint:
          provider === "openai_compatible" ? translationEndpoint.trim() : null,
        translationModel:
          provider === "openai_compatible" ? translationModel.trim() : null,
        translationApiKeyEnv:
          provider === "openai_compatible"
            ? translationApiKeyEnv.trim() || null
            : null,
        confirmExternalTranslation:
          provider === "openai_compatible" && translationConsent,
      });
      // Consent is per job: the next job needs a fresh tick.
      setTranslationConsent(false);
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
    setExportOverwritePath(null);
    setExportPath((prev) =>
      /\.(srt|vtt|txt|json)$/i.test(prev) ? deriveOutputPath(prev, `.${format}`) : prev,
    );
  };

  const exportSubtitles = async (overwrite: boolean) => {
    if (demo) { setActionMsg(m.demoNote); return; }
    if (!exportPath.trim()) {
      setMediaError(m.needPath);
      return;
    }
    setMediaError(null);
    setExporting(true);
    try {
      const res = await invoke<{ status: string; output_path: string }>(
        "media_export_subtitles",
        {
          cues,
          format: exportFormat,
          outputPath: exportPath.trim(),
          bilingual,
          // First attempt never overwrites; true only from the
          // explicit confirmation below.
          overwrite,
        },
      );
      if (res.status === "output_exists") {
        setExportOverwritePath(res.output_path);
        return;
      }
      setExportOverwritePath(null);
      setActionMsg(`${m.exportedTo} ${res.output_path}`);
      if (!muxSubtitlePath) setMuxSubtitlePath(res.output_path);
    } catch (e) {
      setMediaError(String(e));
    } finally {
      setExporting(false);
    }
  };

  const muxSubtitles = async () => {
    if (demo) { setActionMsg(m.demoNote); return; }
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
        // Reached only via the mux confirmation step above.
        overwrite: true,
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
    <section className="panel">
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
            {m.duration2}:{" "}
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
          <select
            value={provider}
            onChange={(e) => {
              setProvider(e.target.value);
              setTranslationConsent(false);
            }}
          >
            <option value="none">{m.providerNone}</option>
            <option value="local">{m.providerLocal}</option>
            <option value="tinytranslate">{m.providerTiny}</option>
            <option value="bergamot">{m.providerBergamot}</option>
            <option value="mock">{m.providerMock}</option>
            <option value="openai_compatible">{m.providerExternal}</option>
          </select>
        </label>
      </div>
      {provider === "openai_compatible" && (
        <>
          <div className="grid2">
            <label className="field">
              {m.translationEndpoint}
              <input
                value={translationEndpoint}
                onChange={(e) => {
                  setTranslationEndpoint(e.target.value);
                  setTranslationConsent(false);
                }}
                placeholder={m.translationEndpointPlaceholder}
                dir="ltr"
              />
            </label>
            <label className="field">
              {m.translationModel}
              <input
                value={translationModel}
                onChange={(e) => setTranslationModel(e.target.value)}
                placeholder={m.translationModelPlaceholder}
                dir="ltr"
              />
            </label>
            <label className="field">
              {m.translationApiKeyEnv}
              <input
                value={translationApiKeyEnv}
                onChange={(e) => setTranslationApiKeyEnv(e.target.value)}
                placeholder={m.translationApiKeyEnvPlaceholder}
                dir="ltr"
              />
            </label>
          </div>
          <label className="check">
            <input
              type="checkbox"
              checked={translationConsent}
              onChange={(e) => setTranslationConsent(e.target.checked)}
            />
            {m.translationConsent}
          </label>
        </>
      )}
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
          {!demo && looksLikeVideo(videoPath) &&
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
                onChange={(e) => {
                  setExportPath(e.target.value);
                  setExportOverwritePath(null);
                }}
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
          {exportOverwritePath ? (
            <>
              <p className="hint" dir="auto">
                {m.exportOverwriteConfirm}{" "}
                <span dir="ltr">{exportOverwritePath}</span>
              </p>
              <div className="row">
                <button onClick={() => exportSubtitles(true)} disabled={exporting}>
                  {exporting ? m.exporting : m.exportOverwriteYes}
                </button>
                <button
                  className="ghost"
                  onClick={() => setExportOverwritePath(null)}
                  disabled={exporting}
                >
                  {m.exportOverwriteCancel}
                </button>
              </div>
            </>
          ) : (
            <div className="row">
              <button
                onClick={() => exportSubtitles(false)}
                disabled={exporting || !exportPath.trim()}
              >
                {exporting ? m.exporting : m.exportButton}
              </button>
            </div>
          )}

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

export function McpSettings({ uiLang, demo = false }: { uiLang: UiLang; demo?: boolean }) {
  const m = strings[uiLang];
  const [status, setStatus] = useState<McpStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [copyMsg, setCopyMsg] = useState<string | null>(null);
  const snippetRef = useRef<HTMLTextAreaElement | null>(null);

  const load = useCallback(async () => {
    if (demo) {
      setStatus({ executable_path: "/usr/bin/avatype-mcp", exists: true, config_snippet: '{\n  "mcpServers": {\n    "avatype": { "command": "avatype-mcp" }\n  }\n}', notes: "" });
      setLoading(false);
      return;
    }
    setLoading(true);
    try {
      setStatus(await invoke<McpStatus>("mcp_status"));
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [demo]);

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
    <section className="panel">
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

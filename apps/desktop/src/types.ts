// Shared shapes exchanged with the Rust backend (Tauri commands).
// These mirror src-tauri/src/lib.rs DTOs; do not rename fields.

export interface Status {
  model_installed: boolean;
  model_dir: string;
  dictating: boolean;
  pack_id: string;
  lang: string;
  downloading: boolean;
}

export interface PackInfo {
  id: string;
  languages: string[];
  total_bytes: number;
  installed: boolean;
  default: boolean;
}

export interface HistoryEntry {
  at: number;
  language: string;
  text: string;
  duration_s: number;
}

export interface SettingsDto {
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
  /** Dictation performance preference: "auto" | "low" | "balanced" | "max". */
  dictation_perf: string;
}

export interface ProgressPayload {
  done: number;
  total: number;
  percent: number;
  phase: string;
  file: string;
}

export interface InsertionDiagnostics {
  session: string;
  wl_copy: boolean;
  wtype: boolean;
  ydotool: boolean;
  enigo: boolean;
  method: string;
}

export interface InsertionResult {
  outcome: "inserted" | "pasted" | "copied-only" | "failed";
  detail: string | null;
}

export type DictationPhase = "idle" | "recording" | "transcribing" | "completed" | "error";

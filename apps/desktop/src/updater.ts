// In-app updater client (0.5.6).
//
// Two paths, chosen by how this install may be updated
// (Rust `updater_install_kind`):
//
// - "plugin" (Linux AppImage, Windows, macOS): the Tauri updater
//   plugin checks https://4rsh14.github.io/avatype/latest.json,
//   downloads the platform updater artifact, verifies its
//   minisign signature against the public key in tauri.conf.json
//   and installs it. Nothing installs without the user pressing
//   the install button in the banner.
// - "package_manager" (Linux deb/rpm or any non-AppImage Linux
//   install): the plugin must not overwrite a package-manager
//   owned install, so we only run the version.json check
//   (Rust `check_for_updates`, crates/avatype-update) and show
//   verified-download guidance: the offered artifact URL and its
//   published SHA-256, to fetch from the project page and verify
//   before handing the package to the system package manager.
//
// Privacy: a check is one plain HTTPS GET of a static metadata
// file. No telemetry, account or install identifier is sent.
// Launch checks are throttled to once per 6 hours (persisted in
// prefs) and fully opt-out (Settings → Updates → Off / Manual
// only). Offline failure on a launch check is silent; a manual
// check reports its result honestly. A check never blocks
// dictation.
import { invoke } from "@tauri-apps/api/core";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export const OFFICIAL_VERSION_JSON_URL =
  "https://4rsh14.github.io/avatype/version.json";
export const UPDATE_CHECK_INTERVAL_MS = 6 * 60 * 60 * 1000;

export type InstallKind = "plugin" | "package_manager";

/** Shape returned by the Rust `check_for_updates` command. */
export interface VersionJsonCheck {
  status: string;
  current_version: string;
  latest_version: string | null;
  notes: string | null;
  notes_url: string | null;
  artifact_format: string | null;
  artifact_size_bytes: number | null;
  artifact_url: string | null;
  artifact_sha256: string | null;
  signature_status: string;
  signature_detail: string;
  message: string;
  metadata_configured: boolean;
}

export type UpdateOffer =
  | {
      kind: "plugin";
      version: string;
      notes: string | null;
      /** Live plugin handle; install via installPluginUpdate. */
      update: Update;
    }
  | {
      kind: "guidance";
      version: string;
      notes: string | null;
      artifactUrl: string | null;
      artifactSha256: string | null;
      artifactFormat: string | null;
    };

export interface UpdateCheckOutcome {
  /** Offer to show in the banner, or null when nothing to offer. */
  offer: UpdateOffer | null;
  /** Raw version.json result when that path ran (manual check
   *  reporting / fallback); null when the plugin path decided. */
  versionJson: VersionJsonCheck | null;
  /** True when the plugin path found no update (up to date). */
  pluginUpToDate: boolean;
  /** Diagnostic when a path failed; launch checks stay silent. */
  error: string | null;
}

/** Throttle: a launch check is due only when the last persisted
 *  check is at least UPDATE_CHECK_INTERVAL_MS old. A clock that
 *  moved backwards counts as due rather than never checking. */
export function launchCheckDue(
  lastCheckAt: number | null,
  now: number = Date.now(),
): boolean {
  if (lastCheckAt === null || !Number.isFinite(lastCheckAt)) return true;
  const age = now - lastCheckAt;
  return age < 0 || age >= UPDATE_CHECK_INTERVAL_MS;
}

export async function installKind(): Promise<InstallKind> {
  try {
    const kind = await invoke<string>("updater_install_kind");
    return kind === "plugin" ? "plugin" : "package_manager";
  } catch {
    // Unknown install shape: never attempt an in-place install.
    return "package_manager";
  }
}

/** version.json check via Rust. An empty Settings URL means the
 *  official document; AVATYPE_UPDATE_METADATA_URL still wins in
 *  Rust when set. */
export async function checkVersionJson(
  settingsUrl: string,
): Promise<VersionJsonCheck> {
  return invoke<VersionJsonCheck>("check_for_updates", {
    metadataUrl: settingsUrl.trim() || OFFICIAL_VERSION_JSON_URL,
  });
}

function guidanceOffer(r: VersionJsonCheck): UpdateOffer | null {
  if (r.status !== "update_available" || !r.latest_version) return null;
  return {
    kind: "guidance",
    version: r.latest_version,
    notes: r.notes,
    artifactUrl: r.artifact_url,
    artifactSha256: r.artifact_sha256,
    artifactFormat: r.artifact_format,
  };
}

/**
 * Run one update check on the path this install supports.
 * Plugin path first where allowed; if the plugin check itself
 * fails (e.g. latest.json not published yet, offline), fall back
 * to the version.json check so the user still gets an honest
 * answer and download guidance instead of silence on a manual
 * check. Never downloads or installs anything.
 */
export async function runUpdateCheck(
  settingsUrl: string,
): Promise<UpdateCheckOutcome> {
  const kind = await installKind();
  if (kind === "plugin") {
    try {
      const update = await check({ timeout: 30_000 });
      if (update) {
        return {
          offer: {
            kind: "plugin",
            version: update.version,
            notes: update.body ?? null,
            update,
          },
          versionJson: null,
          pluginUpToDate: false,
          error: null,
        };
      }
      return {
        offer: null,
        versionJson: null,
        pluginUpToDate: true,
        error: null,
      };
    } catch (e) {
      // Fall through to version.json guidance below.
      try {
        const r = await checkVersionJson(settingsUrl);
        return {
          offer: guidanceOffer(r),
          versionJson: r,
          pluginUpToDate: false,
          error: String(e),
        };
      } catch (e2) {
        return {
          offer: null,
          versionJson: null,
          pluginUpToDate: false,
          error: String(e2),
        };
      }
    }
  }
  try {
    const r = await checkVersionJson(settingsUrl);
    return {
      offer: guidanceOffer(r),
      versionJson: r,
      pluginUpToDate: false,
      error: null,
    };
  } catch (e) {
    return {
      offer: null,
      versionJson: null,
      pluginUpToDate: false,
      error: String(e),
    };
  }
}

/**
 * Download + install a plugin offer with progress (0-100, or
 * null when the server sent no content length). The plugin
 * verifies the minisign signature before installing; a mismatch
 * rejects and nothing is installed. On Windows the installer
 * exits the app itself (and restarts it after install); on
 * macOS/Linux the caller prompts for relaunch afterwards.
 */
export async function installPluginUpdate(
  update: Update,
  onProgress: (pct: number | null) => void,
): Promise<void> {
  let downloaded = 0;
  let contentLength: number | null = null;
  await update.downloadAndInstall((event) => {
    if (event.event === "Started") {
      contentLength = event.data.contentLength ?? null;
      onProgress(contentLength ? 0 : null);
    } else if (event.event === "Progress") {
      downloaded += event.data.chunkLength;
      onProgress(
        contentLength
          ? Math.min(100, Math.round((downloaded / contentLength) * 100))
          : null,
      );
    } else if (event.event === "Finished") {
      onProgress(100);
    }
  });
}

export async function relaunchApp(): Promise<void> {
  await relaunch();
}

/** Open the fixed project page (Rust command; URL is not
 *  frontend-supplied). */
export async function openProjectPage(): Promise<void> {
  await invoke("open_project_page");
}

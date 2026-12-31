package app.avatype

import java.util.Locale

/**
 * Pure model-pack management state (0.5.5): installed / partial /
 * not-downloaded classification, storage formatting, and the
 * action a row should offer. No Android types; [EngineHolder]
 * supplies the on-disk facts and [MainActivity] renders.
 *
 * Download honesty rules this encodes:
 * - Nothing downloads without an explicit user tap: every state
 *   only ever *offers* an action, and an interrupted download
 *   offers Resume (partial files are kept by the core) rather
 *   than restarting silently or auto-retrying in a loop. Each tap
 *   is exactly one bounded attempt.
 * - A pack counts as installed only when the core's probe says so
 *   (pinned-manifest SHA-256 verification happens in the core at
 *   download/install time; a corrupt or incompatible pack never
 *   probes as installed).
 * - A partial download is visible as its own state instead of
 *   looking identical to "never downloaded".
 */
enum class PackState {
    INSTALLED,
    DOWNLOADING,
    PARTIAL,
    NOT_DOWNLOADED,
}

/** The one action a pack row / banner should offer, if any. */
enum class PackAction {
    SELECT,
    DOWNLOAD,
    RESUME,
    NONE,
}

object ModelManagement {
    /**
     * Classify [pack]. [installed] is the core-probed installed
     * set; [modelFileNames] are the file names in the models
     * directory; [downloadingPack] is the pack currently inside
     * the native download call, if any.
     *
     * Partial detection: a leftover file belonging to this pack
     * (e.g. `en-fa.tzf` or a `.part`/`.tmp` sibling the core kept
     * for resume) while the core does not probe the pack as
     * installed. Shared files (silero_vad.onnx, tinylid.bin,
     * tinypar.tpar) belong to every pack and never mark one pack
     * partial on their own. The `pack.` prefix is exact, so the
     * `fa` pack is not confused by `en-fa.tzf`.
     */
    fun packState(
        pack: String,
        installed: Set<String>,
        modelFileNames: Collection<String>,
        downloadingPack: String?,
    ): PackState = when {
        pack in installed -> PackState.INSTALLED
        pack == downloadingPack -> PackState.DOWNLOADING
        modelFileNames.any { it.startsWith("$pack.") } -> PackState.PARTIAL
        else -> PackState.NOT_DOWNLOADED
    }

    /** Offered action for [state]; downloading offers none (cancel is separate). */
    fun actionFor(state: PackState): PackAction = when (state) {
        PackState.INSTALLED -> PackAction.SELECT
        PackState.DOWNLOADING -> PackAction.NONE
        PackState.PARTIAL -> PackAction.RESUME
        PackState.NOT_DOWNLOADED -> PackAction.DOWNLOAD
    }

    /**
     * True when any covering pack of [language] is partial, i.e.
     * selecting it should offer resume rather than a fresh
     * download. Installed covering packs win over partial ones.
     */
    fun languageState(
        language: DictationLanguage,
        installed: Set<String>,
        modelFileNames: Collection<String>,
        downloadingPack: String?,
    ): PackState {
        val states = language.packs.map {
            packState(it, installed, modelFileNames, downloadingPack)
        }
        return when {
            PackState.INSTALLED in states -> PackState.INSTALLED
            PackState.DOWNLOADING in states -> PackState.DOWNLOADING
            PackState.PARTIAL in states -> PackState.PARTIAL
            else -> PackState.NOT_DOWNLOADED
        }
    }

    /** "36.6 MB" / "714.8 KB" / "512 B" (decimal, like pack sizes). */
    fun formatBytes(bytes: Long): String = when {
        bytes < 0 -> "0 B"
        bytes < 1_000 -> "$bytes B"
        bytes < 1_000_000 ->
            String.format(Locale.US, "%.1f KB", bytes / 1_000.0)
        bytes < 1_000_000_000 ->
            String.format(Locale.US, "%.1f MB", bytes / 1_000_000.0)
        else -> String.format(Locale.US, "%.2f GB", bytes / 1_000_000_000.0)
    }

    /**
     * Storage snapshot for the Models screen: actual bytes the
     * models directory occupies (shared files counted once, as on
     * disk), how many packs probe as installed, and free space on
     * the volume. [freeBytes] < 0 means unknown.
     */
    data class StorageSummary(
        val modelsBytes: Long,
        val installedPackCount: Int,
        val freeBytes: Long,
    )

    fun storageSummary(
        modelFileSizes: Collection<Long>,
        installed: Set<String>,
        freeBytes: Long,
    ): StorageSummary = StorageSummary(
        modelsBytes = modelFileSizes.filter { it > 0 }.sum(),
        installedPackCount = installed.size,
        freeBytes = freeBytes,
    )
}

package app.avatype

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInfo
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.widget.Toast
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.util.UUID
import java.util.concurrent.atomic.AtomicBoolean
import javax.net.ssl.HttpsURLConnection

/**
 * Android shell for the in-app updater (0.5.6): the HTTPS fetch of
 * version.json, the APK download with progress/cancel, SHA-256 +
 * signing-certificate verification, and the PackageInstaller
 * session handoff. Decision logic lives in UpdateCore.kt (pure,
 * unit-tested); this file is only I/O and platform APIs.
 *
 * Privacy: a plain HTTPS GET of a static file. No account, no
 * identifier, no telemetry, no query string; the User-Agent is the
 * bare app name (the platform default would carry the device
 * model and Android version). The staged-rollout seed is random,
 * generated on first use, stored only in app preferences and only
 * ever hashed on-device (see UpdateCore.inRollout).
 *
 * Install safety, fail closed at every step: the downloaded bytes
 * must match the metadata size and SHA-256 exactly; the APK's
 * package, versionName and versionCode must match the offer; its
 * signing certificate(s) must equal the installed app's and
 * include the fingerprint pinned in the metadata and compiled
 * into this build. Only then is a PackageInstaller session
 * committed with user action required, so Android shows its own
 * update/cancel prompt. Nothing installs silently, ever.
 */
object UpdateClient {
    const val METADATA_URL =
        "https://4rsh14.github.io/avatype/version.json"

    /**
     * Release signing-certificate SHA-256, pinned at build time
     * (same value scripts/generate-version-json.py publishes).
     * Metadata naming any other certificate is refused even if it
     * were somehow served from the right host: a key rotation
     * ships in an app update first, deliberately.
     */
    const val PINNED_CERT_SHA256 =
        "775d4726737bbe1adb89e470739a3fefceae6d05154f76ab646f8a3b2d1edb50"

    private const val CONNECT_TIMEOUT_MS = 10_000
    private const val READ_TIMEOUT_MS = 30_000

    /** True only for the signed release package, never debug. */
    fun isReleasePackage(context: Context): Boolean =
        context.packageName == UPDATE_PACKAGE_ID

    fun installedVersion(context: Context): Pair<SemVer, Long>? {
        val info = try {
            context.packageManager.getPackageInfo(context.packageName, 0)
        } catch (e: Exception) {
            return null
        }
        val version = SemVer.parse(info.versionName ?: return null)
            ?: return null
        return version to versionCodeOf(info)
    }

    /** Metadata arch name for this device ("aarch64", …). */
    fun deviceArch(): String =
        when (Build.SUPPORTED_ABIS.firstOrNull()) {
            "arm64-v8a" -> "aarch64"
            "armeabi-v7a", "armeabi" -> "armv7"
            "x86_64" -> "x86_64"
            else -> "universal"
        }

    // -- Fetch ---------------------------------------------------------

    /**
     * Blocking; call off the UI thread. Null on any failure
     * (offline, non-200, oversized, invalid document): automatic
     * checks fail silently, manual checks report "check failed".
     */
    fun fetchMetadata(): UpdateMetadata? {
        var connection: HttpsURLConnection? = null
        return try {
            connection = openHttps(METADATA_URL)
            connection.setRequestProperty("Accept", "application/json")
            if (connection.responseCode != HttpURLConnection.HTTP_OK) {
                return null
            }
            if (!isHttps(connection.url)) return null
            val bytes = connection.inputStream.use { input ->
                val buffer = ByteArray(8192)
                val out = java.io.ByteArrayOutputStream()
                while (true) {
                    val read = input.read(buffer)
                    if (read < 0) break
                    out.write(buffer, 0, read)
                    if (out.size() > UpdateMetadataParser.MAX_METADATA_BYTES) {
                        return null
                    }
                }
                out.toByteArray()
            }
            UpdateMetadataParser.parse(bytes)
        } catch (e: Exception) {
            null
        } finally {
            connection?.disconnect()
        }
    }

    private fun openHttps(url: String): HttpsURLConnection {
        require(UpdateMetadataParser.isHttpsUrl(url)) { "not https" }
        val connection = URL(url).openConnection() as HttpsURLConnection
        connection.connectTimeout = CONNECT_TIMEOUT_MS
        connection.readTimeout = READ_TIMEOUT_MS
        connection.instanceFollowRedirects = true
        connection.useCaches = false
        connection.setRequestProperty("User-Agent", "AvaType")
        // Identity encoding: byte counts and hashes must describe
        // the artifact itself, never a transport encoding of it.
        connection.setRequestProperty("Accept-Encoding", "identity")
        return connection
    }

    private fun isHttps(url: URL): Boolean = url.protocol == "https"

    // -- Download --------------------------------------------------------

    enum class DownloadResult { OK, CANCELLED, FAILED }

    /** Cache file a verified APK for [offer] lives in. */
    fun apkFile(context: Context, offer: UpdateOffer): File =
        File(updateDir(context), "AvaType-${offer.version}-android.apk")

    private fun updateDir(context: Context): File =
        File(context.cacheDir, "updates").apply { mkdirs() }

    /** Drop stale downloads (other versions, partials). */
    fun cleanStaleDownloads(context: Context, keep: File? = null) {
        updateDir(context).listFiles()?.forEach { file ->
            if (keep == null || file.absolutePath != keep.absolutePath) {
                file.delete()
            }
        }
    }

    /**
     * Blocking download to [dest] via a `.part` sibling, hashing
     * while writing. [onProgress] gets 0..100. Cancellation is
     * polled per chunk (the read timeout bounds a stalled socket);
     * a cancelled/failed download deletes its partial file (no
     * resume: a retry restarts, a verified file is reused whole).
     */
    fun downloadApk(
        offer: UpdateOffer,
        dest: File,
        cancelled: AtomicBoolean,
        onProgress: (Int) -> Unit,
    ): DownloadResult {
        val expectedSize = offer.artifact.sizeBytes ?: return DownloadResult.FAILED
        val expectedSha = offer.artifact.sha256 ?: return DownloadResult.FAILED
        val part = File(dest.parentFile, dest.name + ".part")
        var connection: HttpsURLConnection? = null
        try {
            connection = openHttps(offer.artifact.url)
            if (connection.responseCode != HttpURLConnection.HTTP_OK) {
                return DownloadResult.FAILED
            }
            if (!isHttps(connection.url)) return DownloadResult.FAILED
            val declared = connection.contentLengthLong
            if (declared >= 0 && declared != expectedSize) {
                return DownloadResult.FAILED
            }
            val digest = MessageDigest.getInstance("SHA-256")
            var total = 0L
            var lastPercent = -1
            connection.inputStream.use { input ->
                FileOutputStream(part).use { output ->
                    val buffer = ByteArray(64 * 1024)
                    while (true) {
                        if (cancelled.get()) {
                            part.delete()
                            return DownloadResult.CANCELLED
                        }
                        val read = input.read(buffer)
                        if (read < 0) break
                        total += read
                        if (total > expectedSize) {
                            part.delete()
                            return DownloadResult.FAILED
                        }
                        digest.update(buffer, 0, read)
                        output.write(buffer, 0, read)
                        val percent =
                            (total * 100 / expectedSize).toInt()
                        if (percent != lastPercent) {
                            lastPercent = percent
                            onProgress(percent)
                        }
                    }
                    output.fd.sync()
                }
            }
            if (cancelled.get()) {
                part.delete()
                return DownloadResult.CANCELLED
            }
            if (total != expectedSize) {
                part.delete()
                return DownloadResult.FAILED
            }
            val actualSha = digest.digest().toHex()
            if (!MessageDigest.isEqual(
                    actualSha.toByteArray(Charsets.US_ASCII),
                    expectedSha.toByteArray(Charsets.US_ASCII),
                )
            ) {
                part.delete()
                return DownloadResult.FAILED
            }
            dest.delete()
            if (!part.renameTo(dest)) {
                part.delete()
                return DownloadResult.FAILED
            }
            onProgress(100)
            return DownloadResult.OK
        } catch (e: Exception) {
            part.delete()
            return if (cancelled.get()) {
                DownloadResult.CANCELLED
            } else {
                DownloadResult.FAILED
            }
        } finally {
            connection?.disconnect()
        }
    }

    /**
     * Re-verify an already-downloaded file (reuse after the
     * install-permission detour or a process restart): exact size
     * and SHA-256, then the full APK check in [verifyApk].
     */
    fun verifyDownloadedFile(
        context: Context,
        offer: UpdateOffer,
        file: File,
    ): Boolean {
        val expectedSize = offer.artifact.sizeBytes ?: return false
        val expectedSha = offer.artifact.sha256 ?: return false
        if (!file.isFile || file.length() != expectedSize) return false
        val digest = MessageDigest.getInstance("SHA-256")
        try {
            file.inputStream().use { input ->
                val buffer = ByteArray(64 * 1024)
                while (true) {
                    val read = input.read(buffer)
                    if (read < 0) break
                    digest.update(buffer, 0, read)
                }
            }
        } catch (e: Exception) {
            return false
        }
        if (!MessageDigest.isEqual(
                digest.digest().toHex().toByteArray(Charsets.US_ASCII),
                expectedSha.toByteArray(Charsets.US_ASCII),
            )
        ) {
            return false
        }
        return verifyApk(context, offer, file)
    }

    // -- APK verification --------------------------------------------------

    /**
     * Package, version and signing-certificate checks on the
     * downloaded APK, all fail-closed. The archive's signer set
     * must equal the installed app's signer set and contain both
     * the metadata fingerprint and this build's pinned one.
     */
    fun verifyApk(
        context: Context,
        offer: UpdateOffer,
        file: File,
    ): Boolean {
        val metadataCert = offer.artifact.signingCertSha256 ?: return false
        if (metadataCert != PINNED_CERT_SHA256) return false
        val pm = context.packageManager
        val archive = archiveInfo(pm, file) ?: return false
        if (archive.packageName != UPDATE_PACKAGE_ID) return false
        if (archive.packageName != context.packageName) return false
        val archiveVersion = SemVer.parse(archive.versionName ?: return false)
            ?: return false
        if (archiveVersion.compareTo(offer.version) != 0) return false
        val installed = try {
            pm.getPackageInfo(context.packageName, signingFlags())
        } catch (e: Exception) {
            return false
        }
        val archiveCode = versionCodeOf(archive)
        if (archiveCode <= versionCodeOf(installed)) return false
        if (offer.artifact.versionCode != null &&
            archiveCode != offer.artifact.versionCode
        ) {
            return false
        }
        val archiveCerts = certFingerprints(archive)
        val installedCerts = certFingerprints(installed)
        if (archiveCerts.isEmpty() || installedCerts.isEmpty()) return false
        if (archiveCerts != installedCerts) return false
        return PINNED_CERT_SHA256 in archiveCerts &&
            metadataCert in archiveCerts
    }

    private fun signingFlags(): Int =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            PackageManager.GET_SIGNING_CERTIFICATES
        } else {
            @Suppress("DEPRECATION")
            PackageManager.GET_SIGNATURES
        }

    private fun archiveInfo(pm: PackageManager, file: File): PackageInfo? =
        try {
            pm.getPackageArchiveInfo(file.absolutePath, signingFlags())
        } catch (e: Exception) {
            null
        }

    private fun versionCodeOf(info: PackageInfo): Long =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            info.longVersionCode
        } else {
            @Suppress("DEPRECATION")
            info.versionCode.toLong()
        }

    /** SHA-256 fingerprints (lowercase hex) of the current signers. */
    private fun certFingerprints(info: PackageInfo): Set<String> {
        val signatures = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            info.signingInfo?.apkContentsSigners
        } else {
            @Suppress("DEPRECATION")
            info.signatures
        } ?: return emptySet()
        return signatures.map { signature ->
            MessageDigest.getInstance("SHA-256")
                .digest(signature.toByteArray()).toHex()
        }.toSet()
    }

    private fun ByteArray.toHex(): String =
        joinToString("") { "%02x".format(it) }

    // -- Install handoff -----------------------------------------------------

    /** "Install unknown apps" permission for this app (API 26+). */
    fun canRequestInstalls(context: Context): Boolean =
        context.packageManager.canRequestPackageInstalls()

    /** System settings page where the user grants that permission. */
    fun openInstallPermissionSettings(activity: Activity) {
        val intent = Intent(
            Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
            Uri.parse("package:${activity.packageName}"),
        )
        try {
            activity.startActivity(intent)
        } catch (e: Exception) {
            // Some OEM builds lack the per-app page; fall back to
            // the app-details page rather than crashing.
            try {
                activity.startActivity(
                    Intent(
                        Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                        Uri.parse("package:${activity.packageName}"),
                    ),
                )
            } catch (ignored: Exception) {
                // Nothing sensible left; the banner stays put.
            }
        }
    }

    /**
     * Commit [file] to a PackageInstaller session. Android then
     * shows its native update/cancel prompt (user action is
     * explicitly required where the API allows saying so); the
     * result arrives in [UpdateInstallReceiver]. Returns false
     * when the session could not even be created/committed.
     * Call only after [verifyApk] passed and permission is held.
     */
    fun install(context: Context, file: File): Boolean {
        val installer = context.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(
            PackageInstaller.SessionParams.MODE_FULL_INSTALL,
        ).apply {
            setAppPackageName(context.packageName)
            setSize(file.length())
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                setRequireUserAction(
                    PackageInstaller.SessionParams.USER_ACTION_REQUIRED,
                )
            }
        }
        var session: PackageInstaller.Session? = null
        return try {
            val sessionId = installer.createSession(params)
            session = installer.openSession(sessionId)
            session.openWrite("avatype-update.apk", 0, file.length())
                .use { output ->
                    file.inputStream().use { input ->
                        input.copyTo(output)
                    }
                    session.fsync(output)
                }
            val callback = Intent(context, UpdateInstallReceiver::class.java)
                .setAction(UpdateInstallReceiver.ACTION_INSTALL_RESULT)
                .putExtra(
                    UpdateInstallReceiver.EXTRA_APK_PATH,
                    file.absolutePath,
                )
            val pending = PendingIntent.getBroadcast(
                context,
                sessionId,
                callback,
                PendingIntent.FLAG_UPDATE_CURRENT or
                    PendingIntent.FLAG_MUTABLE,
            )
            session.commit(pending.intentSender)
            true
        } catch (e: Exception) {
            try {
                session?.abandon()
            } catch (ignored: Exception) {
                // Already gone; the failure toast is what matters.
            }
            false
        } finally {
            try {
                session?.close()
            } catch (ignored: Exception) {
                // Closing a committed/abandoned session is best-effort.
            }
        }
    }
}

/**
 * Update preferences in the existing `avatype` SharedPreferences
 * file: opt-out switch (default on), last-check throttle stamp,
 * skipped/snoozed version, and the on-device rollout seed.
 */
object UpdatePrefs {
    private const val PREFS = "avatype"
    private const val KEY_ENABLED = "update_check_enabled"
    private const val KEY_LAST_CHECK = "update_last_check_ms"
    private const val KEY_SKIPPED = "update_skipped_version"
    private const val KEY_SNOOZE_VERSION = "update_snooze_version"
    private const val KEY_SNOOZE_UNTIL = "update_snooze_until_ms"
    private const val KEY_ROLLOUT_SEED = "update_rollout_seed"

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    /** Automatic launch checks; on unless the user opted out. */
    fun enabled(context: Context): Boolean =
        prefs(context).getBoolean(KEY_ENABLED, true)

    fun setEnabled(context: Context, value: Boolean) {
        prefs(context).edit().putBoolean(KEY_ENABLED, value).apply()
    }

    fun lastCheckMs(context: Context): Long =
        prefs(context).getLong(KEY_LAST_CHECK, 0L)

    fun setLastCheckMs(context: Context, value: Long) {
        prefs(context).edit().putLong(KEY_LAST_CHECK, value).apply()
    }

    fun skippedVersion(context: Context): SemVer? =
        prefs(context).getString(KEY_SKIPPED, null)?.let(SemVer::parse)

    fun setSkippedVersion(context: Context, version: SemVer) {
        prefs(context).edit()
            .putString(KEY_SKIPPED, version.toString()).apply()
    }

    fun snoozedVersion(context: Context): SemVer? =
        prefs(context).getString(KEY_SNOOZE_VERSION, null)
            ?.let(SemVer::parse)

    fun snoozeUntilMs(context: Context): Long =
        prefs(context).getLong(KEY_SNOOZE_UNTIL, 0L)

    fun setSnooze(context: Context, version: SemVer, untilMs: Long) {
        prefs(context).edit()
            .putString(KEY_SNOOZE_VERSION, version.toString())
            .putLong(KEY_SNOOZE_UNTIL, untilMs)
            .apply()
    }

    /**
     * Opaque rollout seed: random, created once, stored only here,
     * hashed on-device for bucketing, never transmitted anywhere.
     */
    fun rolloutSeed(context: Context): String {
        val existing = prefs(context).getString(KEY_ROLLOUT_SEED, null)
        if (!existing.isNullOrEmpty()) return existing
        val seed = UUID.randomUUID().toString()
        prefs(context).edit().putString(KEY_ROLLOUT_SEED, seed).apply()
        return seed
    }
}

/**
 * PackageInstaller result callback. The system fills in
 * EXTRA_STATUS; STATUS_PENDING_USER_ACTION carries the confirm
 * intent Android wants shown (its native update/cancel prompt),
 * which is launched as-is. Success/failure clean up the
 * downloaded APK and say so plainly. Exported=false in the
 * manifest: only our own PendingIntent can reach it.
 */
class UpdateInstallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != ACTION_INSTALL_RESULT) return
        val status = intent.getIntExtra(
            PackageInstaller.EXTRA_STATUS,
            PackageInstaller.STATUS_FAILURE,
        )
        when (status) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                val confirm = if (
                    Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
                ) {
                    intent.getParcelableExtra(
                        Intent.EXTRA_INTENT, Intent::class.java,
                    )
                } else {
                    @Suppress("DEPRECATION")
                    intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)
                }
                if (confirm != null) {
                    confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    try {
                        context.startActivity(confirm)
                    } catch (e: Exception) {
                        toast(context, R.string.update_install_failed)
                    }
                } else {
                    toast(context, R.string.update_install_failed)
                }
            }
            PackageInstaller.STATUS_SUCCESS -> {
                deleteApk(intent)
                toast(context, R.string.update_install_success)
            }
            else -> {
                // Includes user cancellation: keep it quiet-ish but
                // honest, and never leave the APK lying around.
                deleteApk(intent)
                if (status != PackageInstaller.STATUS_FAILURE_ABORTED) {
                    toast(context, R.string.update_install_failed)
                }
            }
        }
    }

    private fun deleteApk(intent: Intent) {
        intent.getStringExtra(EXTRA_APK_PATH)?.let { path ->
            try {
                File(path).delete()
            } catch (ignored: Exception) {
                // Cache cleanup is best-effort.
            }
        }
    }

    private fun toast(context: Context, resId: Int) {
        // The IME/app locale resolution lives in AppPrefs; a toast
        // from a receiver uses the same localized resources.
        val localized = AppPrefs.localizedContext(context)
        Toast.makeText(localized, resId, Toast.LENGTH_LONG).show()
    }

    companion object {
        const val ACTION_INSTALL_RESULT =
            "app.avatype.action.UPDATE_INSTALL_RESULT"
        const val EXTRA_APK_PATH = "app.avatype.extra.UPDATE_APK_PATH"
    }
}

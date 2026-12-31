package app.avatype

import java.security.MessageDigest

/**
 * Pure in-app-update decision logic (0.5.6): semantic versions,
 * version.json (schema v1) parsing/validation, the launch-check
 * throttle, and skip/later suppression. No Android types and no
 * I/O, so JVM unit tests cover it directly; the Android shell
 * (UpdateClient.kt, MainActivity) does the network, download,
 * certificate check and PackageInstaller handoff.
 *
 * This mirrors crates/avatype-update (metadata.rs / version.rs /
 * paths.rs) for the fields Android acts on, so the phone and the
 * Rust core can never disagree about what a release document
 * means: HTTPS-only artifact URLs, mandatory SHA-256 + size for
 * downloadable artifacts, withdrawn/prerelease-on-stable releases
 * never offered, critical releases bypass a skip, staged rollout
 * bucketed from a seed that is generated and kept only on the
 * device (hashed here, never transmitted), and no downgrade
 * offers ever — including no rollback offer: a withdrawn running
 * release simply produces no banner on Android.
 *
 * The JSON parser is hand-rolled like the theme/TextSync parsers:
 * org.json is an Android stub in JVM unit tests, and a strict
 * little parser (duplicate keys rejected, depth/size capped) is
 * the safer way to read a remote document anyway. Unknown fields
 * are ignored for forward compatibility (the generator emits
 * `min_supported_version` and the Android `version_code`, which
 * the Rust schema does not model but Android needs); unknown
 * platform/format/channel values reject the whole document,
 * exactly like the Rust serde enums.
 */

// -- Semantic versions ------------------------------------------------

/**
 * Semver 2.0 version, precedence rules identical to
 * crates/avatype-update/src/version.rs: leading `v` accepted,
 * build metadata kept for display but ignored for precedence,
 * numeric prerelease identifiers rank below alphanumeric ones,
 * a release outranks its own prereleases, leading zeros rejected.
 */
data class SemVer(
    val major: Long,
    val minor: Long,
    val patch: Long,
    val prerelease: List<String> = emptyList(),
    val build: String? = null,
) : Comparable<SemVer> {
    val isPrerelease: Boolean get() = prerelease.isNotEmpty()

    override fun compareTo(other: SemVer): Int {
        val core = compareValuesBy(
            this, other, SemVer::major, SemVer::minor, SemVer::patch,
        )
        if (core != 0) return core
        return when {
            prerelease.isEmpty() && other.prerelease.isEmpty() -> 0
            prerelease.isEmpty() -> 1
            other.prerelease.isEmpty() -> -1
            else -> {
                for (i in 0 until minOf(prerelease.size, other.prerelease.size)) {
                    val ord = comparePrereleaseIdent(
                        prerelease[i], other.prerelease[i],
                    )
                    if (ord != 0) return ord
                }
                prerelease.size.compareTo(other.prerelease.size)
            }
        }
    }

    override fun toString(): String = buildString {
        append(major).append('.').append(minor).append('.').append(patch)
        if (prerelease.isNotEmpty()) {
            append('-').append(prerelease.joinToString("."))
        }
        if (build != null) append('+').append(build)
    }

    companion object {
        /** Strict parse; null on anything malformed. */
        fun parse(input: String): SemVer? {
            var s = input.trim()
            if (s.startsWith("v")) s = s.substring(1)
            if (s.isEmpty() || s.length > 128) return null
            if (s.any { it.isISOControl() || it == ' ' }) return null
            var build: String? = null
            val plus = s.indexOf('+')
            if (plus >= 0) {
                build = s.substring(plus + 1)
                s = s.substring(0, plus)
                if (build.split('.').any { !validIdent(it) }) return null
            }
            var prerelease: List<String> = emptyList()
            val dash = s.indexOf('-')
            if (dash >= 0) {
                prerelease = s.substring(dash + 1).split('.')
                s = s.substring(0, dash)
                for (id in prerelease) {
                    if (!validIdent(id)) return null
                    if (id.all { it.isDigit() } &&
                        id.length > 1 && id.startsWith("0")
                    ) {
                        return null
                    }
                }
            }
            val parts = s.split('.')
            if (parts.size != 3) return null
            val nums = parts.map { part ->
                if (part.isEmpty() || !part.all { it.isDigit() }) {
                    return null
                }
                if (part.length > 1 && part.startsWith("0")) return null
                part.toLongOrNull() ?: return null
            }
            return SemVer(nums[0], nums[1], nums[2], prerelease, build)
        }

        private fun validIdent(s: String): Boolean =
            s.isNotEmpty() && s.all { it.isLetterOrDigit() && it.code < 128 || it == '-' }

        private fun comparePrereleaseIdent(a: String, b: String): Int {
            val aNum = a.all { it.isDigit() }
            val bNum = b.all { it.isDigit() }
            return when {
                aNum && bNum ->
                    // No leading zeros, so length then lex = numeric.
                    a.length.compareTo(b.length).let {
                        if (it != 0) it else a.compareTo(b)
                    }
                aNum -> -1
                bNum -> 1
                else -> a.compareTo(b)
            }
        }
    }
}

// -- Metadata model -----------------------------------------------------

data class UpdateArtifact(
    val platform: String,
    val arch: String,
    val format: String,
    val url: String,
    val sizeBytes: Long?,
    val sha256: String?,
    val packageId: String?,
    /** Normalized lowercase hex, colons stripped. */
    val signingCertSha256: String?,
    /** Android only (generator extension); null when absent. */
    val versionCode: Long?,
    val minOsVersion: String?,
)

data class UpdateRelease(
    val version: SemVer,
    val channel: String,
    val notes: String,
    val notesUrl: String?,
    val publishedAtUnix: Long,
    val rolloutPercent: Int,
    val withdrawn: Boolean,
    val critical: Boolean,
    /** Generator extension: oldest install this release may update. */
    val minSupportedVersion: SemVer?,
    val artifacts: List<UpdateArtifact>,
)

data class UpdateMetadata(
    val schemaVersion: Int,
    val generatedAtUnix: Long,
    val releases: List<UpdateRelease>,
)

/** A validated, offerable Android update. */
data class UpdateOffer(
    val version: SemVer,
    val notes: String,
    val notesUrl: String?,
    val publishedAtUnix: Long,
    val critical: Boolean,
    val artifact: UpdateArtifact,
)

enum class UpdateNotOfferedReason {
    /** Debug/other package: never offer the signed release. */
    WRONG_PACKAGE,
    SKIPPED_BY_USER,
    SNOOZED_BY_USER,
    STAGED_ROLLOUT,
    /** Installed build is older than min_supported_version. */
    BELOW_MIN_SUPPORTED,
    /** Metadata artifact cannot be trusted/used as an upgrade. */
    UNUSABLE_ARTIFACT,
}

sealed interface UpdateDecision {
    data object UpToDate : UpdateDecision
    data class Available(val offer: UpdateOffer) : UpdateDecision
    data class NotOffered(
        val latest: SemVer,
        val reason: UpdateNotOfferedReason,
    ) : UpdateDecision

    /** No stable Android release in the document at all. */
    data object NoMatchingRelease : UpdateDecision
}

// -- Throttle / suppression ----------------------------------------------

/** Automatic launch checks run at most once per 6 hours. */
const val UPDATE_CHECK_INTERVAL_MS: Long = 6L * 60 * 60 * 1000

/** "Later" snoozes that one version for 24 hours. */
const val UPDATE_SNOOZE_MS: Long = 24L * 60 * 60 * 1000

/**
 * Is an automatic check due? [lastCheckMs] 0 = never checked.
 * A last-check in the future (clock moved backwards) counts as
 * due and is overwritten, so a wrong clock can never wedge the
 * throttle shut forever.
 */
fun updateCheckDue(nowMs: Long, lastCheckMs: Long): Boolean {
    if (lastCheckMs <= 0L) return true
    if (lastCheckMs > nowMs) return true
    return nowMs - lastCheckMs >= UPDATE_CHECK_INTERVAL_MS
}

// -- Rollout bucketing (mirrors metadata.rs) ------------------------------

/** Deterministic bucket in 0..10000 for one install + release. */
fun rolloutBucket(seed: String, version: SemVer, channel: String): Int {
    val digest = MessageDigest.getInstance("SHA-256").apply {
        update("avatype-rollout-v1\u0000".toByteArray(Charsets.UTF_8))
        update(seed.toByteArray(Charsets.UTF_8))
        update(0)
        update(version.toString().toByteArray(Charsets.UTF_8))
        update(0)
        update(channel.toByteArray(Charsets.UTF_8))
    }.digest()
    val n = ((digest[0].toInt() and 0xFF) shl 24) or
        ((digest[1].toInt() and 0xFF) shl 16) or
        ((digest[2].toInt() and 0xFF) shl 8) or
        (digest[3].toInt() and 0xFF)
    return ((n.toLong() and 0xFFFFFFFFL) % 10_000L).toInt()
}

fun inRollout(
    seed: String?,
    version: SemVer,
    channel: String,
    percent: Int,
): Boolean = when {
    percent >= 100 -> true
    percent <= 0 -> false
    seed.isNullOrEmpty() -> false
    else -> rolloutBucket(seed, version, channel) < percent * 100
}

// -- Decision ---------------------------------------------------------------

/**
 * Pure evaluation for this install. Picks the newest stable,
 * non-withdrawn, non-prerelease release carrying an Android APK
 * for [deviceArch] (exact arch preferred, `universal` accepted)
 * and offers it only when every gate passes; never a downgrade.
 *
 * [manual] is an explicit "check now" tap: it bypasses staged
 * rollout and the user's own skip/later (asking explicitly is how
 * a skipped version is un-skipped), but never the package,
 * version, artifact-trust or min-supported gates. Critical
 * releases bypass skip/later even on automatic checks.
 */
fun evaluateUpdate(
    metadata: UpdateMetadata,
    installedPackage: String,
    currentVersion: SemVer,
    currentVersionCode: Long,
    deviceArch: String,
    skippedVersion: SemVer?,
    snoozedVersion: SemVer?,
    snoozeUntilMs: Long,
    nowMs: Long,
    manual: Boolean,
    rolloutSeed: String?,
): UpdateDecision {
    if (installedPackage != UPDATE_PACKAGE_ID) {
        // app.avatype.debug (or anything else) must never be
        // offered the signed app.avatype release as its update.
        val latest = metadata.releases.maxOfOrNull { it.version }
            ?: return UpdateDecision.NoMatchingRelease
        return UpdateDecision.NotOffered(
            latest, UpdateNotOfferedReason.WRONG_PACKAGE,
        )
    }

    fun androidArtifact(release: UpdateRelease): UpdateArtifact? {
        var universal: UpdateArtifact? = null
        for (artifact in release.artifacts) {
            if (artifact.platform != "android" ||
                artifact.format != "apk"
            ) {
                continue
            }
            when (artifact.arch) {
                deviceArch -> return artifact
                "universal" -> universal = artifact
            }
        }
        return universal
    }

    val matching = metadata.releases.filter { release ->
        release.channel == "stable" &&
            !release.withdrawn &&
            !release.version.isPrerelease &&
            androidArtifact(release) != null
    }
    val candidate = matching
        .filter { it.version > currentVersion }
        .maxByOrNull { it.version }
        ?: return if (matching.isEmpty()) {
            UpdateDecision.NoMatchingRelease
        } else {
            UpdateDecision.UpToDate
        }
    val artifact = androidArtifact(candidate)!!

    fun notOffered(reason: UpdateNotOfferedReason) =
        UpdateDecision.NotOffered(candidate.version, reason)

    // Artifact trust gates, fail closed: the APK must be for this
    // package, carry the pinned-certificate fingerprint and a
    // versionCode greater than the installed one (Android would
    // refuse a same/lower code anyway; refusing here keeps the
    // banner honest instead of downloading a dead end).
    if (artifact.packageId != UPDATE_PACKAGE_ID ||
        artifact.signingCertSha256 == null ||
        artifact.sha256 == null ||
        artifact.sizeBytes == null ||
        artifact.versionCode == null ||
        artifact.versionCode <= currentVersionCode
    ) {
        return notOffered(UpdateNotOfferedReason.UNUSABLE_ARTIFACT)
    }
    val minSupported = candidate.minSupportedVersion
    if (minSupported != null && currentVersion < minSupported) {
        return notOffered(UpdateNotOfferedReason.BELOW_MIN_SUPPORTED)
    }
    if (!manual && !candidate.critical) {
        if (skippedVersion == candidate.version) {
            return notOffered(UpdateNotOfferedReason.SKIPPED_BY_USER)
        }
        if (snoozedVersion == candidate.version &&
            nowMs < snoozeUntilMs
        ) {
            return notOffered(UpdateNotOfferedReason.SNOOZED_BY_USER)
        }
    }
    if (!manual &&
        !inRollout(
            rolloutSeed, candidate.version, candidate.channel,
            candidate.rolloutPercent,
        )
    ) {
        return notOffered(UpdateNotOfferedReason.STAGED_ROLLOUT)
    }
    return UpdateDecision.Available(
        UpdateOffer(
            version = candidate.version,
            notes = candidate.notes,
            notesUrl = candidate.notesUrl,
            publishedAtUnix = candidate.publishedAtUnix,
            critical = candidate.critical,
            artifact = artifact,
        ),
    )
}

/** The only package the signed release may ever update. */
const val UPDATE_PACKAGE_ID: String = "app.avatype"

// -- version.json parsing/validation -----------------------------------------

object UpdateMetadataParser {
    const val SCHEMA_VERSION: Int = 1
    const val MAX_METADATA_BYTES: Int = 1024 * 1024
    private const val MAX_RELEASES = 64
    private const val MAX_ARTIFACTS = 32
    private const val MAX_NOTES_CHARS = 20_000
    private const val MAX_ARTIFACT_BYTES = 2L * 1024 * 1024 * 1024

    private val PLATFORMS = setOf("linux", "windows", "macos", "android", "ios")
    private val ARCHES = setOf("x86_64", "aarch64", "armv7", "universal")
    private val FORMATS = setOf(
        "tauri_bundle", "app_image", "deb", "rpm", "msi", "nsis",
        "dmg", "apk", "app_store", "archive", "binary",
    )
    private val CHANNELS = setOf("stable", "beta", "nightly")

    /** Parse + validate; null on anything malformed/hostile. */
    fun parse(bytes: ByteArray): UpdateMetadata? {
        if (bytes.isEmpty() || bytes.size > MAX_METADATA_BYTES) return null
        val text = try {
            String(bytes, Charsets.UTF_8)
        } catch (e: Exception) {
            return null
        }
        // Reject invalid UTF-8 rather than silently replacing it:
        // a re-encode round trip must reproduce the input bytes.
        if (!text.toByteArray(Charsets.UTF_8).contentEquals(bytes)) {
            return null
        }
        val root = UpdateJsonParser(text).parseDocument() as? UpdateJson.Obj
            ?: return null
        return try {
            validate(root)
        } catch (e: InvalidMetadata) {
            null
        }
    }

    private fun validate(root: UpdateJson.Obj): UpdateMetadata? {
        val schema = root.long("schema_version") ?: return null
        if (schema != SCHEMA_VERSION.toLong()) return null
        val generated = root.longOr("generated_at_unix", 0L)
        if (generated < 0) return null
        val releasesJson = root.array("releases") ?: return null
        if (releasesJson.isEmpty() || releasesJson.size > MAX_RELEASES) {
            return null
        }
        val releases = ArrayList<UpdateRelease>(releasesJson.size)
        val seenReleases = HashSet<Pair<String, String>>()
        for (item in releasesJson) {
            val release = validateRelease(item as? UpdateJson.Obj ?: return null)
                ?: return null
            if (!seenReleases.add(release.version.toString() to release.channel)) {
                return null
            }
            releases.add(release)
        }
        return UpdateMetadata(SCHEMA_VERSION, generated, releases)
    }

    private fun validateRelease(obj: UpdateJson.Obj): UpdateRelease? {
        val version = SemVer.parse(obj.string("version") ?: return null)
            ?: return null
        val channel = obj.string("channel") ?: return null
        if (channel !in CHANNELS) return null
        val notes = obj.stringOr("notes", "")
        if (notes.length > MAX_NOTES_CHARS) return null
        if (notes.any { it.isISOControl() && it != '\n' && it != '\t' }) {
            return null
        }
        val notesUrl = obj.stringOrNull("notes_url")
        if (notesUrl != null && !isHttpsUrl(notesUrl)) return null
        val published = obj.longOr("published_at_unix", 0L)
        if (published < 0) return null
        val rollout = obj.longOr("rollout_percent", 100L)
        if (rollout !in 0..100) return null
        val withdrawn = obj.boolOr("withdrawn", false)
        val critical = obj.boolOr("critical", false)
        // Rollback is validated for shape (target must be older)
        // even though Android never offers one.
        val rollback = obj.fields["rollback"]
        if (rollback != null && rollback !is UpdateJson.Null) {
            val rb = rollback as? UpdateJson.Obj ?: return null
            val to = SemVer.parse(rb.string("to_version") ?: return null)
                ?: return null
            if (to >= version) return null
            val reason = rb.stringOrNull("reason")
            if (reason != null && reason.length > MAX_NOTES_CHARS) return null
        }
        val minSupportedRaw = obj.stringOrNull("min_supported_version")
        val minSupported = minSupportedRaw?.let {
            SemVer.parse(it) ?: return null
        }
        val artifactsJson = obj.array("artifacts") ?: return null
        if (artifactsJson.isEmpty() || artifactsJson.size > MAX_ARTIFACTS) {
            return null
        }
        val artifacts = ArrayList<UpdateArtifact>(artifactsJson.size)
        val seenArtifacts = HashSet<Triple<String, String, String>>()
        for (item in artifactsJson) {
            val artifact = validateArtifact(item as? UpdateJson.Obj ?: return null)
                ?: return null
            val key = Triple(artifact.platform, artifact.arch, artifact.format)
            if (!seenArtifacts.add(key)) return null
            artifacts.add(artifact)
        }
        return UpdateRelease(
            version = version,
            channel = channel,
            notes = notes,
            notesUrl = notesUrl,
            publishedAtUnix = published,
            rolloutPercent = rollout.toInt(),
            withdrawn = withdrawn,
            critical = critical,
            minSupportedVersion = minSupported,
            artifacts = artifacts,
        )
    }

    private fun validateArtifact(obj: UpdateJson.Obj): UpdateArtifact? {
        val platform = obj.string("platform") ?: return null
        val arch = obj.string("arch") ?: return null
        val format = obj.string("format") ?: return null
        if (platform !in PLATFORMS || arch !in ARCHES || format !in FORMATS) {
            return null
        }
        val url = obj.string("url") ?: return null
        if (!isHttpsUrl(url)) return null
        val size = obj.longOrNull("size_bytes")
        val shaRaw = obj.stringOrNull("sha256")
        val packageId = obj.stringOrNull("package_id")
        val certRaw = obj.stringOrNull("signing_cert_sha256")
        val versionCode = obj.longOrNull("version_code")
        val minOs = obj.stringOrNull("min_os_version")
        if (minOs != null && !isDottedNumeric(minOs)) return null
        if (versionCode != null && versionCode <= 0) return null

        // Platform/format combinations, as in metadata.rs.
        when {
            platform == "ios" && format == "app_store" -> {
                val host = urlHost(url)
                if (host != "apps.apple.com" && host != "itunes.apple.com") {
                    return null
                }
                if (shaRaw != null || size != null) return null
            }
            platform == "ios" -> return null
            format == "app_store" -> return null
            platform == "android" && format == "apk" -> {
                if (packageId == null || !isValidPackageId(packageId)) {
                    return null
                }
            }
            platform == "android" -> return null
        }

        var sha: String? = null
        if (format != "app_store") {
            if (size == null || size <= 0 || size > MAX_ARTIFACT_BYTES) {
                return null
            }
            if (shaRaw == null || !isHex64(shaRaw)) return null
            sha = shaRaw.lowercase()
        }
        var cert: String? = null
        if (certRaw != null) {
            val normalized = certRaw.replace(":", "").lowercase()
            if (!isHex64(normalized)) return null
            cert = normalized
        }
        // Detached signature fields come as a pair or not at all.
        val signature = obj.stringOrNull("signature")
        val signatureAlg = obj.stringOrNull("signature_algorithm")
        if ((signature == null) != (signatureAlg == null)) return null
        if (signature != null &&
            (signature.isEmpty() || signature.length > 8192 ||
                signature.any { it.isISOControl() && it != '\n' })
        ) {
            return null
        }
        if (signatureAlg != null &&
            (signatureAlg.isEmpty() || signatureAlg.length > 64 ||
                !signatureAlg.all {
                    it.isLetterOrDigit() && it.code < 128 ||
                        it == '-' || it == '_'
                })
        ) {
            return null
        }
        return UpdateArtifact(
            platform = platform,
            arch = arch,
            format = format,
            url = url,
            sizeBytes = size,
            sha256 = sha,
            packageId = packageId,
            signingCertSha256 = cert,
            versionCode = versionCode,
            minOsVersion = minOs,
        )
    }

    /**
     * HTTPS only, host required, no userinfo, no whitespace or
     * control characters (paths.rs validate_fetch_url, no loopback
     * exception on the phone).
     */
    fun isHttpsUrl(url: String): Boolean {
        if (url.isEmpty() || url.length > 4096) return false
        if (url.any { it.isISOControl() || it == ' ' }) return false
        if (!url.startsWith("https://")) return false
        val authority = url.substring(8)
            .substringBefore('/').substringBefore('?').substringBefore('#')
        if (authority.isEmpty() || authority.contains('@')) return false
        return urlHost(url).isNotEmpty()
    }

    private fun urlHost(url: String): String {
        val authority = url.substringAfter("://", "")
            .substringBefore('/').substringBefore('?').substringBefore('#')
        val host = if (authority.startsWith("[")) {
            authority.substringBefore(']').trim('[', ']')
        } else {
            authority.substringBefore(':')
        }
        return host.lowercase()
    }

    private fun isHex64(s: String): Boolean =
        s.length == 64 && s.all {
            it in '0'..'9' || it in 'a'..'f' || it in 'A'..'F'
        }

    private fun isValidPackageId(s: String): Boolean =
        s.isNotEmpty() && s.length <= 255 && s.contains('.') &&
            s.all { it.isLetterOrDigit() && it.code < 128 || it == '.' || it == '_' }

    private fun isDottedNumeric(s: String): Boolean =
        s.isNotEmpty() && s.length <= 64 &&
            s.split('.').all { part ->
                part.isNotEmpty() && part.all { it.isDigit() } &&
                    part.toLongOrNull() != null
            }
}

// -- Minimal strict JSON ------------------------------------------------------

/**
 * Just enough JSON for version.json: objects, arrays, strings
 * (full escape handling incl. surrogate pairs), numbers kept as
 * raw text, booleans, null. Duplicate keys, trailing garbage,
 * unescaped control characters and nesting past 32 are rejected.
 */
private sealed interface UpdateJson {
    data class Obj(val fields: Map<String, UpdateJson>) : UpdateJson {
        /** Required string; null when absent, throws when mistyped. */
        fun string(name: String): String? = when (val v = fields[name]) {
            null -> null
            is Str -> v.value
            else -> throw InvalidMetadata()
        }

        fun stringOr(name: String, default: String): String =
            stringOrNull(name) ?: default

        /** Optional string: absent/null -> null, mistyped -> throw. */
        fun stringOrNull(name: String): String? = when (val v = fields[name]) {
            null, Null -> null
            is Str -> v.value
            else -> throw InvalidMetadata()
        }

        fun long(name: String): Long? = when (val v = fields[name]) {
            null -> null
            is Num -> v.long() ?: throw InvalidMetadata()
            else -> throw InvalidMetadata()
        }

        fun longOr(name: String, default: Long): Long =
            longOrNull(name) ?: default

        fun longOrNull(name: String): Long? = when (val v = fields[name]) {
            null, Null -> null
            is Num -> v.long() ?: throw InvalidMetadata()
            else -> throw InvalidMetadata()
        }

        fun boolOr(name: String, default: Boolean): Boolean =
            when (val v = fields[name]) {
                null, Null -> default
                is Bool -> v.value
                else -> throw InvalidMetadata()
            }

        fun array(name: String): List<UpdateJson>? = when (val v = fields[name]) {
            null -> null
            is Arr -> v.items
            else -> throw InvalidMetadata()
        }
    }

    data class Arr(val items: List<UpdateJson>) : UpdateJson
    data class Str(val value: String) : UpdateJson
    data class Num(val raw: String) : UpdateJson {
        /** Integral value only; fractions/exponents are invalid here. */
        fun long(): Long? {
            if (raw.any { it == '.' || it == 'e' || it == 'E' }) return null
            return raw.toLongOrNull()
        }
    }

    data class Bool(val value: Boolean) : UpdateJson
    data object Null : UpdateJson
}

/** Control-flow signal: the document is invalid; parse() -> null. */
private class InvalidMetadata : Exception()

private class UpdateJsonParser(private val text: String) {
    private var pos = 0

    fun parseDocument(): UpdateJson? {
        val value = parseValue(0) ?: return null
        skipWhitespace()
        return if (pos == text.length) value else null
    }

    private fun skipWhitespace() {
        while (pos < text.length && text[pos] in " \t\n\r") pos++
    }

    private fun parseValue(depth: Int): UpdateJson? {
        if (depth > 32) return null
        skipWhitespace()
        if (pos >= text.length) return null
        return when (text[pos]) {
            '{' -> parseObject(depth)
            '[' -> parseArray(depth)
            '"' -> parseString()?.let { UpdateJson.Str(it) }
            't' -> parseLiteral("true", UpdateJson.Bool(true))
            'f' -> parseLiteral("false", UpdateJson.Bool(false))
            'n' -> parseLiteral("null", UpdateJson.Null)
            '-', in '0'..'9' -> parseNumber()
            else -> null
        }
    }

    private fun parseLiteral(word: String, value: UpdateJson): UpdateJson? {
        if (!text.startsWith(word, pos)) return null
        pos += word.length
        return value
    }

    private fun parseObject(depth: Int): UpdateJson? {
        pos++ // '{'
        val fields = LinkedHashMap<String, UpdateJson>()
        skipWhitespace()
        if (pos < text.length && text[pos] == '}') {
            pos++
            return UpdateJson.Obj(fields)
        }
        while (true) {
            skipWhitespace()
            if (pos >= text.length || text[pos] != '"') return null
            val key = parseString() ?: return null
            skipWhitespace()
            if (pos >= text.length || text[pos] != ':') return null
            pos++
            val value = parseValue(depth + 1) ?: return null
            if (fields.put(key, value) != null) return null // duplicate
            skipWhitespace()
            if (pos >= text.length) return null
            when (text[pos]) {
                ',' -> pos++
                '}' -> {
                    pos++
                    return UpdateJson.Obj(fields)
                }
                else -> return null
            }
        }
    }

    private fun parseArray(depth: Int): UpdateJson? {
        pos++ // '['
        val items = ArrayList<UpdateJson>()
        skipWhitespace()
        if (pos < text.length && text[pos] == ']') {
            pos++
            return UpdateJson.Arr(items)
        }
        while (true) {
            items.add(parseValue(depth + 1) ?: return null)
            if (items.size > 4096) return null
            skipWhitespace()
            if (pos >= text.length) return null
            when (text[pos]) {
                ',' -> pos++
                ']' -> {
                    pos++
                    return UpdateJson.Arr(items)
                }
                else -> return null
            }
        }
    }

    private fun parseString(): String? {
        // Caller checked text[pos] == '"'.
        pos++
        val out = StringBuilder()
        while (pos < text.length) {
            val c = text[pos++]
            when {
                c == '"' -> return out.toString()
                c == '\\' -> {
                    if (pos >= text.length) return null
                    when (val esc = text[pos++]) {
                        '"' -> out.append('"')
                        '\\' -> out.append('\\')
                        '/' -> out.append('/')
                        'b' -> out.append('\b')
                        'f' -> out.append('\u000C')
                        'n' -> out.append('\n')
                        'r' -> out.append('\r')
                        't' -> out.append('\t')
                        'u' -> {
                            val first = parseHex4() ?: return null
                            when {
                                first in 0xD800..0xDBFF -> {
                                    // High surrogate: a low one must follow.
                                    if (pos + 1 >= text.length ||
                                        text[pos] != '\\' ||
                                        text[pos + 1] != 'u'
                                    ) {
                                        return null
                                    }
                                    pos += 2
                                    val second = parseHex4() ?: return null
                                    if (second !in 0xDC00..0xDFFF) return null
                                    out.append(first.toChar())
                                    out.append(second.toChar())
                                }
                                first in 0xDC00..0xDFFF -> return null
                                else -> out.append(first.toChar())
                            }
                        }
                        else -> return null
                    }
                }
                c.isISOControl() -> return null
                else -> out.append(c)
            }
            if (out.length > 262_144) return null
        }
        return null
    }

    private fun parseHex4(): Int? {
        if (pos + 4 > text.length) return null
        var value = 0
        repeat(4) {
            val digit = text[pos++].digitToIntOrNull(16) ?: return null
            value = value * 16 + digit
        }
        return value
    }

    private fun parseNumber(): UpdateJson? {
        val start = pos
        if (text[pos] == '-') pos++
        if (pos >= text.length) return null
        when {
            text[pos] == '0' -> pos++
            text[pos] in '1'..'9' -> {
                while (pos < text.length && text[pos].isDigit()) pos++
            }
            else -> return null
        }
        if (pos < text.length && text[pos] == '.') {
            pos++
            if (pos >= text.length || !text[pos].isDigit()) return null
            while (pos < text.length && text[pos].isDigit()) pos++
        }
        if (pos < text.length && (text[pos] == 'e' || text[pos] == 'E')) {
            pos++
            if (pos < text.length && (text[pos] == '+' || text[pos] == '-')) {
                pos++
            }
            if (pos >= text.length || !text[pos].isDigit()) return null
            while (pos < text.length && text[pos].isDigit()) pos++
        }
        return UpdateJson.Num(text.substring(start, pos))
    }
}

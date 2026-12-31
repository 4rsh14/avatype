package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM unit tests for the 0.5.6 in-app updater core: semver
 * precedence (mirroring crates/avatype-update), version.json
 * schema-v1 parsing/validation against a fixture shaped exactly
 * like scripts/generate-version-json.py output, the 6-hour launch
 * throttle, and skip/later/rollout/debug decision gates.
 */
class UpdateCoreTest {

    // -- Fixture: generator-shaped version.json ---------------------
    // Same field set/order the release pipeline emits: 12 artifacts
    // (linux app_image/deb/rpm/archive, windows nsis/msi/archive,
    // macos dmg x2/archive x2, android apk on gh-pages with
    // package_id, signing_cert_sha256 and version_code), plus
    // min_supported_version on the release.

    private val cert =
        "775d4726737bbe1adb89e470739a3fefceae6d05154f76ab646f8a3b2d1edb50"

    private fun sha(c: Char) = c.toString().repeat(64)

    private fun artifact(
        platform: String,
        arch: String,
        format: String,
        url: String,
        size: Long = 123456,
        sha256: String = sha('a'),
        extra: String = "",
    ): String =
        """{"platform":"$platform","arch":"$arch","format":"$format",""" +
            """"url":"$url","size_bytes":$size,"sha256":"$sha256"$extra}"""

    private fun androidArtifact(
        version: String = "0.5.6",
        versionCode: Long = 13,
        extra: String = ""","package_id":"app.avatype",""" +
            """"signing_cert_sha256":"$cert","version_code":$versionCode""",
        url: String =
            "https://4rsh14.github.io/avatype/AvaType-$version-android.apk",
        sha256: String = sha('b'),
    ): String = artifact(
        "android", "universal", "apk", url,
        size = 23456789, sha256 = sha256, extra = extra,
    )

    private fun releaseJson(
        version: String = "0.5.6",
        channel: String = "stable",
        extra: String = "",
        artifacts: String = defaultArtifacts(version),
    ): String =
        """{"version":"$version","channel":"$channel",""" +
            """"notes":"What changed in $version.",""" +
            """"notes_url":"https://github.com/4rsh14/avatype/blob/main/""" +
            """docs/en/release-notes-$version.md",""" +
            """"published_at_unix":1767225600,"rollout_percent":100,""" +
            """"withdrawn":false,"rollback":null,"critical":false,""" +
            """"min_supported_version":"0.5.1"$extra,""" +
            """"artifacts":[$artifacts]}"""

    private fun defaultArtifacts(version: String): String {
        val base =
            "https://github.com/4rsh14/avatype/releases/download/v$version"
        return listOf(
            artifact(
                "linux", "x86_64", "app_image",
                "$base/AvaType-$version-linux-x86_64.AppImage",
            ),
            artifact(
                "linux", "x86_64", "deb",
                "$base/AvaType-$version-linux-x86_64.deb",
            ),
            artifact(
                "linux", "x86_64", "rpm",
                "$base/AvaType-$version-linux-x86_64.rpm",
            ),
            artifact(
                "windows", "x86_64", "nsis",
                "$base/AvaType-$version-windows-x86_64-setup.exe",
            ),
            artifact(
                "windows", "x86_64", "msi",
                "$base/AvaType-$version-windows-x86_64.msi",
            ),
            artifact(
                "macos", "aarch64", "dmg",
                "$base/AvaType-$version-macos-arm64.dmg",
            ),
            artifact(
                "macos", "x86_64", "dmg",
                "$base/AvaType-$version-macos-x86_64.dmg",
            ),
            artifact(
                "linux", "x86_64", "archive",
                "$base/AvaType-Agent-$version-linux-x86_64.tar.gz",
            ),
            artifact(
                "windows", "x86_64", "archive",
                "$base/AvaType-Agent-$version-windows-x86_64.zip",
            ),
            artifact(
                "macos", "aarch64", "archive",
                "$base/AvaType-Agent-$version-macos-arm64.tar.gz",
            ),
            artifact(
                "macos", "x86_64", "archive",
                "$base/AvaType-Agent-$version-macos-x86_64.tar.gz",
            ),
            androidArtifact(version),
        ).joinToString(",")
    }

    private fun metadataJson(vararg releases: String): ByteArray =
        ("""{"schema_version":1,"generated_at_unix":1767225600,""" +
            """"releases":[${releases.joinToString(",")}]}""")
            .toByteArray(Charsets.UTF_8)

    private fun parse(vararg releases: String): UpdateMetadata {
        val parsed = UpdateMetadataParser.parse(metadataJson(*releases))
        assertNotNull(parsed)
        return parsed!!
    }

    private fun decide(
        metadata: UpdateMetadata,
        installedPackage: String = "app.avatype",
        current: String = "0.5.5",
        currentCode: Long = 12,
        skipped: String? = null,
        snoozed: String? = null,
        snoozeUntil: Long = 0,
        now: Long = 1_000_000L,
        manual: Boolean = false,
        seed: String? = "test-seed",
    ): UpdateDecision = evaluateUpdate(
        metadata = metadata,
        installedPackage = installedPackage,
        currentVersion = SemVer.parse(current)!!,
        currentVersionCode = currentCode,
        deviceArch = "aarch64",
        skippedVersion = skipped?.let { SemVer.parse(it) },
        snoozedVersion = snoozed?.let { SemVer.parse(it) },
        snoozeUntilMs = snoozeUntil,
        nowMs = now,
        manual = manual,
        rolloutSeed = seed,
    )

    // -- Semver -------------------------------------------------------

    @Test
    fun semverPrecedenceIncludingPrereleases() {
        val chain = listOf(
            "1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta",
            "1.0.0-beta", "1.0.0-beta.2", "1.0.0-beta.11",
            "1.0.0-rc.1", "1.0.0",
        )
        for ((a, b) in chain.zipWithNext()) {
            assertTrue(
                "$a < $b",
                SemVer.parse(a)!! < SemVer.parse(b)!!,
            )
        }
        assertTrue(SemVer.parse("0.5.6")!! > SemVer.parse("0.5.5")!!)
        assertTrue(SemVer.parse("0.10.0")!! > SemVer.parse("0.9.9")!!)
        assertTrue(SemVer.parse("2.0.0")!! > SemVer.parse("1.999.999")!!)
        assertTrue(
            SemVer.parse("1.0.0-1")!! < SemVer.parse("1.0.0-alpha")!!,
        )
        assertEquals(SemVer.parse("v1.2.3"), SemVer.parse("1.2.3"))
        // Build metadata ignored for precedence, kept for display.
        assertEquals(
            0,
            SemVer.parse("1.0.0+build.5")!!
                .compareTo(SemVer.parse("1.0.0")!!),
        )
        assertEquals(
            "1.0.0-rc.1+build",
            SemVer.parse("1.0.0-rc.1+build").toString(),
        )
        assertTrue(SemVer.parse("0.5.6-beta.1")!!.isPrerelease)
        assertFalse(SemVer.parse("0.5.6")!!.isPrerelease)
    }

    @Test
    fun malformedVersionsRejected() {
        for (bad in listOf(
            "", "1.2", "1.2.3.4", "01.2.3", "1.02.3", "1.2.x",
            "1.2.3-", "1.2.3-alpha..1", "1.2.3-01", "1.2.3+",
            "a.b.c", "-1.2.3", "99999999999999999999.0.0", "1.2.3 -",
        )) {
            assertNull("must reject $bad", SemVer.parse(bad))
        }
    }

    // -- Throttle -------------------------------------------------------

    @Test
    fun launchCheckThrottle() {
        val now = 100L * UPDATE_CHECK_INTERVAL_MS
        assertTrue(updateCheckDue(now, 0)) // never checked
        assertFalse(updateCheckDue(now, now)) // just checked
        assertFalse(
            updateCheckDue(now, now - UPDATE_CHECK_INTERVAL_MS + 1),
        )
        assertTrue(updateCheckDue(now, now - UPDATE_CHECK_INTERVAL_MS))
        assertTrue(
            updateCheckDue(now, now - UPDATE_CHECK_INTERVAL_MS - 1),
        )
        // Clock moved backwards: due, never wedged shut.
        assertTrue(updateCheckDue(now, now + UPDATE_CHECK_INTERVAL_MS))
        assertEquals(6L * 60 * 60 * 1000, UPDATE_CHECK_INTERVAL_MS)
    }

    // -- Metadata parsing -------------------------------------------------

    @Test
    fun parsesGeneratorFixture() {
        val metadata = parse(releaseJson())
        assertEquals(1, metadata.schemaVersion)
        assertEquals(1767225600L, metadata.generatedAtUnix)
        assertEquals(1, metadata.releases.size)
        val release = metadata.releases[0]
        assertEquals("0.5.6", release.version.toString())
        assertEquals("stable", release.channel)
        assertEquals(100, release.rolloutPercent)
        assertFalse(release.withdrawn)
        assertFalse(release.critical)
        assertEquals("0.5.1", release.minSupportedVersion.toString())
        assertEquals(12, release.artifacts.size)
        val android = release.artifacts.single { it.platform == "android" }
        assertEquals("universal", android.arch)
        assertEquals("apk", android.format)
        assertEquals(
            "https://4rsh14.github.io/avatype/AvaType-0.5.6-android.apk",
            android.url,
        )
        assertEquals(23456789L, android.sizeBytes)
        assertEquals(sha('b'), android.sha256)
        assertEquals("app.avatype", android.packageId)
        assertEquals(cert, android.signingCertSha256)
        assertEquals(13L, android.versionCode)
    }

    @Test
    fun malformedMetadataRejected() {
        val good = releaseJson()
        val cases = listOf(
            "not json".toByteArray(),
            "{}".toByteArray(),
            // Wrong schema version.
            """{"schema_version":2,"releases":[$good]}""".toByteArray(),
            // No releases.
            """{"schema_version":1,"releases":[]}""".toByteArray(),
            // Duplicate release + channel.
            metadataJson(good, good),
            // Trailing garbage.
            (String(metadataJson(good)) + "x").toByteArray(),
            // Duplicate JSON key.
            """{"schema_version":1,"schema_version":1,"releases":[$good]}"""
                .toByteArray(),
            // Rollout over 100.
            metadataJson(
                releaseJson().replace(
                    "\"rollout_percent\":100", "\"rollout_percent\":101",
                ),
            ),
            // Bad version.
            metadataJson(releaseJson(version = "0.5")),
            // HTTP artifact URL.
            metadataJson(
                releaseJson(
                    artifacts = androidArtifact(
                        url = "http://4rsh14.github.io/avatype/a.apk",
                    ),
                ),
            ),
            // Userinfo in URL.
            metadataJson(
                releaseJson(
                    artifacts = androidArtifact(
                        url = "https://user@4rsh14.github.io/a.apk",
                    ),
                ),
            ),
            // Missing checksum.
            metadataJson(
                releaseJson(
                    artifacts = """{"platform":"android",""" +
                        """"arch":"universal","format":"apk",""" +
                        """"url":"https://4rsh14.github.io/a.apk",""" +
                        """"size_bytes":10,"package_id":"app.avatype"}""",
                ),
            ),
            // Bad checksum.
            metadataJson(
                releaseJson(
                    artifacts = androidArtifact(sha256 = "xyz"),
                ),
            ),
            // Zero size.
            metadataJson(
                releaseJson(
                    artifacts = artifact(
                        "android", "universal", "apk",
                        "https://4rsh14.github.io/a.apk", size = 0,
                        extra = ""","package_id":"app.avatype"""",
                    ),
                ),
            ),
            // Android APK without package_id.
            metadataJson(
                releaseJson(
                    artifacts = androidArtifact(extra = ""),
                ),
            ),
            // Unknown format value rejects the document.
            metadataJson(
                releaseJson(
                    artifacts = artifact(
                        "android", "universal", "zip",
                        "https://4rsh14.github.io/a.zip",
                    ),
                ),
            ),
            // Signature without algorithm.
            metadataJson(
                releaseJson(
                    artifacts = androidArtifact(
                        extra = ""","package_id":"app.avatype",""" +
                            """"signature":"abc"""",
                    ),
                ),
            ),
            // Mistyped field (withdrawn as string).
            metadataJson(
                releaseJson().replace(
                    "\"withdrawn\":false", "\"withdrawn\":\"no\"",
                ),
            ),
            // Fractional size.
            metadataJson(
                releaseJson(
                    artifacts = androidArtifact().replace(
                        "\"size_bytes\":23456789", "\"size_bytes\":1.5",
                    ),
                ),
            ),
        )
        for ((index, case) in cases.withIndex()) {
            assertNull(
                "case $index must be rejected",
                UpdateMetadataParser.parse(case),
            )
        }
        // Oversized document.
        assertNull(
            UpdateMetadataParser.parse(
                ByteArray(UpdateMetadataParser.MAX_METADATA_BYTES + 1) {
                    ' '.code.toByte()
                },
            ),
        )
    }

    @Test
    fun certFingerprintNormalized() {
        val colonCert = (0 until 32).joinToString(":") { "AB" }
        val metadata = parse(
            releaseJson(
                artifacts = androidArtifact(
                    extra = ""","package_id":"app.avatype",""" +
                        """"signing_cert_sha256":"$colonCert",""" +
                        """"version_code":13""",
                ),
            ),
        )
        assertEquals(
            "ab".repeat(32),
            metadata.releases[0].artifacts[0].signingCertSha256,
        )
    }

    // -- Decision -----------------------------------------------------------

    @Test
    fun offersNewerStableRelease() {
        val decision = decide(parse(releaseJson()))
        assertTrue(decision is UpdateDecision.Available)
        val offer = (decision as UpdateDecision.Available).offer
        assertEquals("0.5.6", offer.version.toString())
        assertEquals("app.avatype", offer.artifact.packageId)
        assertEquals(cert, offer.artifact.signingCertSha256)
    }

    @Test
    fun neverOffersDowngradeOrSameVersion() {
        val metadata = parse(releaseJson())
        assertEquals(
            UpdateDecision.UpToDate,
            decide(metadata, current = "0.5.6", currentCode = 13),
        )
        assertEquals(
            UpdateDecision.UpToDate,
            decide(metadata, current = "9.9.9", currentCode = 99),
        )
    }

    @Test
    fun debugPackageNeverOffered() {
        val decision = decide(
            parse(releaseJson()),
            installedPackage = "app.avatype.debug",
        )
        assertTrue(decision is UpdateDecision.NotOffered)
        assertEquals(
            UpdateNotOfferedReason.WRONG_PACKAGE,
            (decision as UpdateDecision.NotOffered).reason,
        )
        // Even a manual check cannot offer it.
        assertTrue(
            decide(
                parse(releaseJson()),
                installedPackage = "app.avatype.debug",
                manual = true,
            ) is UpdateDecision.NotOffered,
        )
    }

    @Test
    fun skipAndLaterSuppression() {
        val metadata = parse(releaseJson())
        val skipped = decide(metadata, skipped = "0.5.6")
        assertEquals(
            UpdateNotOfferedReason.SKIPPED_BY_USER,
            (skipped as UpdateDecision.NotOffered).reason,
        )
        // Skipping an older version does not hide a newer one.
        assertTrue(
            decide(metadata, skipped = "0.5.5")
                is UpdateDecision.Available,
        )
        // Manual check is how a skipped version is un-skipped.
        assertTrue(
            decide(metadata, skipped = "0.5.6", manual = true)
                is UpdateDecision.Available,
        )
        // Later: snoozed until the deadline, then offered again.
        val now = 5_000_000L
        val snoozed = decide(
            metadata, snoozed = "0.5.6",
            snoozeUntil = now + UPDATE_SNOOZE_MS, now = now,
        )
        assertEquals(
            UpdateNotOfferedReason.SNOOZED_BY_USER,
            (snoozed as UpdateDecision.NotOffered).reason,
        )
        assertTrue(
            decide(
                metadata, snoozed = "0.5.6",
                snoozeUntil = now, now = now,
            ) is UpdateDecision.Available,
        )
        assertTrue(
            decide(
                metadata, snoozed = "0.5.6",
                snoozeUntil = now + UPDATE_SNOOZE_MS, now = now,
                manual = true,
            ) is UpdateDecision.Available,
        )
    }

    @Test
    fun criticalBypassesSkipAndLater() {
        val metadata = parse(
            releaseJson().replace(
                "\"critical\":false", "\"critical\":true",
            ),
        )
        assertTrue(
            decide(
                metadata, skipped = "0.5.6", snoozed = "0.5.6",
                snoozeUntil = Long.MAX_VALUE,
            ) is UpdateDecision.Available,
        )
    }

    @Test
    fun withdrawnBetaAndPrereleaseNeverOffered() {
        val withdrawn = parse(
            releaseJson().replace(
                "\"withdrawn\":false", "\"withdrawn\":true",
            ),
        )
        assertEquals(UpdateDecision.NoMatchingRelease, decide(withdrawn))
        val beta = parse(releaseJson(channel = "beta"))
        assertEquals(UpdateDecision.NoMatchingRelease, decide(beta))
        val prerelease = parse(releaseJson(version = "0.5.6-rc.1"))
        assertEquals(
            UpdateDecision.NoMatchingRelease, decide(prerelease),
        )
    }

    @Test
    fun unusableArtifactsFailClosed() {
        // version_code not greater than installed.
        val sameCode = parse(
            releaseJson(
                artifacts = androidArtifact(versionCode = 12),
            ),
        )
        assertEquals(
            UpdateNotOfferedReason.UNUSABLE_ARTIFACT,
            (decide(sameCode) as UpdateDecision.NotOffered).reason,
        )
        // No version_code at all.
        val noCode = parse(
            releaseJson(
                artifacts = androidArtifact(
                    extra = ""","package_id":"app.avatype",""" +
                        """"signing_cert_sha256":"$cert"""",
                ),
            ),
        )
        assertTrue(decide(noCode) is UpdateDecision.NotOffered)
        // No pinned certificate.
        val noCert = parse(
            releaseJson(
                artifacts = androidArtifact(
                    extra = ""","package_id":"app.avatype",""" +
                        """"version_code":13""",
                ),
            ),
        )
        assertTrue(decide(noCert) is UpdateDecision.NotOffered)
        // Artifact for another package.
        val otherPackage = parse(
            releaseJson(
                artifacts = androidArtifact(
                    extra = ""","package_id":"app.other",""" +
                        """"signing_cert_sha256":"$cert",""" +
                        """"version_code":13""",
                ),
            ),
        )
        assertTrue(decide(otherPackage) is UpdateDecision.NotOffered)
    }

    @Test
    fun belowMinSupportedNotOffered() {
        val decision = decide(
            parse(releaseJson()),
            current = "0.5.0", currentCode = 10,
        )
        assertEquals(
            UpdateNotOfferedReason.BELOW_MIN_SUPPORTED,
            (decision as UpdateDecision.NotOffered).reason,
        )
        // Exactly at the floor is offerable.
        assertTrue(
            decide(
                parse(releaseJson()),
                current = "0.5.1", currentCode = 9,
            ) is UpdateDecision.Available,
        )
    }

    @Test
    fun stagedRolloutAndManualBypass() {
        val staged = parse(
            releaseJson().replace(
                "\"rollout_percent\":100", "\"rollout_percent\":0",
            ),
        )
        assertEquals(
            UpdateNotOfferedReason.STAGED_ROLLOUT,
            (decide(staged) as UpdateDecision.NotOffered).reason,
        )
        assertTrue(
            decide(staged, manual = true)
                is UpdateDecision.Available,
        )
        // Bucketing matches the Rust core exactly (same seed,
        // version and channel land in the same bucket).
        assertEquals(
            2453,
            rolloutBucket("seed-1", SemVer.parse("0.4.0")!!, "stable"),
        )
        assertEquals(
            7211,
            rolloutBucket("test-seed", SemVer.parse("0.5.6")!!, "stable"),
        )
        assertFalse(
            inRollout("seed-1", SemVer.parse("0.4.0")!!, "stable", 10),
        )
        assertTrue(
            inRollout("seed-1", SemVer.parse("0.4.0")!!, "stable", 50),
        )
        assertTrue(inRollout(null, SemVer.parse("0.4.0")!!, "stable", 100))
        assertFalse(inRollout(null, SemVer.parse("0.4.0")!!, "stable", 50))
    }

    @Test
    fun newestReleaseWins() {
        val metadata = parse(
            releaseJson(version = "0.5.6"),
            releaseJson(
                version = "0.5.7",
                artifacts = androidArtifact(
                    version = "0.5.7", versionCode = 14,
                ),
            ),
        )
        val decision = decide(metadata)
        assertEquals(
            "0.5.7",
            (decision as UpdateDecision.Available).offer.version.toString(),
        )
    }
}

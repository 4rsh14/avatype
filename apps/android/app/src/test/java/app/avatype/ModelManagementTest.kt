package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * JVM unit tests for model-pack management state (0.5.5):
 * installed / downloading / partial / not-downloaded, resume
 * offers for interrupted downloads, and storage formatting.
 */
class ModelManagementTest {

    @Test
    fun installedWinsOverLeftoverFiles() {
        assertEquals(
            PackState.INSTALLED,
            ModelManagement.packState(
                "en-fa", setOf("en-fa"),
                listOf("en-fa.tzf", "silero_vad.onnx"), null,
            ),
        )
    }

    @Test
    fun downloadingStateAndNoOfferedAction() {
        val state = ModelManagement.packState(
            "en-fa", emptySet(), listOf("en-fa.tzf.part"), "en-fa",
        )
        assertEquals(PackState.DOWNLOADING, state)
        assertEquals(PackAction.NONE, ModelManagement.actionFor(state))
    }

    @Test
    fun interruptedDownloadIsPartialAndOffersResume() {
        val state = ModelManagement.packState(
            "en-fa", emptySet(),
            listOf("en-fa.tzf.part", "silero_vad.onnx"), null,
        )
        assertEquals(PackState.PARTIAL, state)
        assertEquals(PackAction.RESUME, ModelManagement.actionFor(state))
    }

    @Test
    fun sharedFilesNeverMarkAPackPartial() {
        assertEquals(
            PackState.NOT_DOWNLOADED,
            ModelManagement.packState(
                "fa", emptySet(),
                listOf("silero_vad.onnx", "tinylid.bin", "tinypar.tpar"),
                null,
            ),
        )
    }

    @Test
    fun faPackNotConfusedByEnFaFiles() {
        // "en-fa.tzf" must not read as a partial "fa" download.
        assertEquals(
            PackState.NOT_DOWNLOADED,
            ModelManagement.packState(
                "fa", emptySet(), listOf("en-fa.tzf.part"), null,
            ),
        )
        assertEquals(
            PackState.PARTIAL,
            ModelManagement.packState(
                "en-fa", emptySet(), listOf("en-fa.tzf.part"), null,
            ),
        )
    }

    @Test
    fun languageStatePrefersInstalledCoveringPack() {
        val fa = Languages.byCode("fa")!!
        // en-fa partial but fa installed: language is available.
        assertEquals(
            PackState.INSTALLED,
            ModelManagement.languageState(
                fa, setOf("fa"), listOf("en-fa.tzf.part"), null,
            ),
        )
        // Nothing installed, en-fa partial: offer resume.
        assertEquals(
            PackState.PARTIAL,
            ModelManagement.languageState(
                fa, emptySet(), listOf("en-fa.tzf.part"), null,
            ),
        )
        assertEquals(
            PackState.NOT_DOWNLOADED,
            ModelManagement.languageState(fa, emptySet(), emptyList(), null),
        )
    }

    @Test
    fun formatBytesDecimal() {
        assertEquals("512 B", ModelManagement.formatBytes(512))
        assertEquals("714.8 KB", ModelManagement.formatBytes(714_826))
        assertEquals("36.6 MB", ModelManagement.formatBytes(36_641_314))
        assertEquals("42.3 MB", ModelManagement.formatBytes(42_345_373))
        assertEquals("1.50 GB", ModelManagement.formatBytes(1_500_000_000))
        assertEquals("0 B", ModelManagement.formatBytes(-5))
    }

    @Test
    fun storageSummaryCountsDiskBytesOnce() {
        val summary = ModelManagement.storageSummary(
            modelFileSizes = listOf(30_111_631, 1_936_861, 3_877_996, 0, -1),
            installed = setOf("en-fa"),
            freeBytes = 5_000_000_000,
        )
        assertEquals(35_926_488L, summary.modelsBytes)
        assertEquals(1, summary.installedPackCount)
        assertEquals(5_000_000_000L, summary.freeBytes)
    }
}

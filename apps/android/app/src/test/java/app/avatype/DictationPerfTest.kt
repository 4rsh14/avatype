package app.avatype

import java.io.File
import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * JVM unit tests for the 0.5.4 dictation thread budgets: the
 * A52s-class table (8 processors, 4 big), single-core and
 * unknown-topology fallbacks, mode parsing, big-core detection
 * from sysfs-shaped fixtures, and long-final worker caps.
 */
class DictationPerfTest {

    private fun threads(
        mode: DictationPerfMode,
        processors: Int,
        bigCores: Int?,
    ): Int = DictationPerf.engineThreads(mode, processors, bigCores)

    @Test
    fun a52sTable() {
        // Galaxy A52s class: 8 processors, 4 big + 4 little.
        assertEquals(4, threads(DictationPerfMode.AUTO, 8, 4))
        assertEquals(2, threads(DictationPerfMode.LOW, 8, 4))
        assertEquals(4, threads(DictationPerfMode.BALANCED, 8, 4))
        assertEquals(6, threads(DictationPerfMode.MAX, 8, 4))
    }

    @Test
    fun singleCoreGetsOneThreadInEveryMode() {
        for (mode in DictationPerfMode.entries) {
            assertEquals(1, threads(mode, 1, null))
            assertEquals(1, threads(mode, 1, 1))
        }
    }

    @Test
    fun unknownBigCoresFallBackToHalfTheProcessors() {
        assertEquals(4, threads(DictationPerfMode.AUTO, 8, null))
        assertEquals(3, threads(DictationPerfMode.AUTO, 6, null))
        assertEquals(2, threads(DictationPerfMode.AUTO, 4, null))
        // processors/2 = 1, clamped up to the 2-thread floor.
        assertEquals(2, threads(DictationPerfMode.AUTO, 3, null))
        assertEquals(2, threads(DictationPerfMode.AUTO, 2, null))
        // Max without topology: processors - 1, capped at 6.
        assertEquals(6, threads(DictationPerfMode.MAX, 8, null))
        assertEquals(5, threads(DictationPerfMode.MAX, 6, null))
        assertEquals(3, threads(DictationPerfMode.MAX, 4, null))
        // Max never drops below the 2-thread floor on tiny devices.
        assertEquals(2, threads(DictationPerfMode.MAX, 2, null))
        assertEquals(2, threads(DictationPerfMode.LOW, 8, null))
    }

    @Test
    fun budgetsAreClampedAndNeverExceedProcessors() {
        // Many big cores: auto still caps at 4, max at 6.
        assertEquals(4, threads(DictationPerfMode.AUTO, 12, 8))
        assertEquals(6, threads(DictationPerfMode.MAX, 12, 8))
        // Few big cores: auto follows them, max adds two.
        assertEquals(2, threads(DictationPerfMode.AUTO, 8, 2))
        assertEquals(4, threads(DictationPerfMode.MAX, 8, 2))
        assertEquals(2, threads(DictationPerfMode.AUTO, 8, 1))
        assertEquals(3, threads(DictationPerfMode.MAX, 8, 1))
        // Homogeneous SoC: every core reads as big.
        assertEquals(4, threads(DictationPerfMode.AUTO, 8, 8))
        assertEquals(6, threads(DictationPerfMode.MAX, 8, 8))
        assertEquals(2, threads(DictationPerfMode.LOW, 2, 2))
    }

    @Test
    fun implausibleBigCoreCountsReadAsUnknown() {
        assertEquals(4, threads(DictationPerfMode.AUTO, 8, 0))
        assertEquals(4, threads(DictationPerfMode.AUTO, 8, -3))
        assertEquals(4, threads(DictationPerfMode.AUTO, 8, 99))
        assertEquals(6, threads(DictationPerfMode.MAX, 8, 99))
    }

    @Test
    fun parseFallsBackToAuto() {
        assertEquals(
            DictationPerfMode.AUTO, DictationPerfMode.parse(null),
        )
        assertEquals(
            DictationPerfMode.AUTO, DictationPerfMode.parse(""),
        )
        assertEquals(
            DictationPerfMode.AUTO, DictationPerfMode.parse("turbo"),
        )
        assertEquals(
            DictationPerfMode.AUTO, DictationPerfMode.parse("auto"),
        )
        assertEquals(
            DictationPerfMode.LOW, DictationPerfMode.parse("low"),
        )
        assertEquals(
            DictationPerfMode.BALANCED,
            DictationPerfMode.parse("balanced"),
        )
        assertEquals(
            DictationPerfMode.MAX, DictationPerfMode.parse("max"),
        )
        // Stored ids are lowercase; tolerate hand-edited prefs.
        assertEquals(
            DictationPerfMode.MAX, DictationPerfMode.parse(" MAX "),
        )
    }

    @Test
    fun longFinalWorkersByModeAndSegmentCap() {
        assertEquals(
            2, DictationPerf.longFinalWorkers(
                DictationPerfMode.AUTO, 10,
            ),
        )
        assertEquals(
            2, DictationPerf.longFinalWorkers(
                DictationPerfMode.BALANCED, 10,
            ),
        )
        assertEquals(
            1, DictationPerf.longFinalWorkers(
                DictationPerfMode.LOW, 10,
            ),
        )
        assertEquals(
            3, DictationPerf.longFinalWorkers(
                DictationPerfMode.MAX, 10,
            ),
        )
        // Capped by the segment count, never below one.
        assertEquals(
            1, DictationPerf.longFinalWorkers(
                DictationPerfMode.MAX, 1,
            ),
        )
        assertEquals(
            2, DictationPerf.longFinalWorkers(
                DictationPerfMode.MAX, 2,
            ),
        )
        assertEquals(
            1, DictationPerf.longFinalWorkers(
                DictationPerfMode.AUTO, 0,
            ),
        )
    }

    @Test
    fun bigCoreCountUsesEightyPercentOfFastest() {
        // A52s-like: 4 x 2.4 GHz big, 4 x 1.8 GHz little
        // (1.8 / 2.4 = 75% < 80%, so little cores excluded).
        assertEquals(
            4,
            DictationPerf.bigCoreCount(
                listOf(
                    2400000, 2400000, 2400000, 2400000,
                    1800000, 1800000, 1800000, 1800000,
                ),
            ),
        )
        // Exactly 80% counts as big.
        assertEquals(
            2, DictationPerf.bigCoreCount(listOf(2000000, 1600000)),
        )
        // Just under 80% does not.
        assertEquals(
            1, DictationPerf.bigCoreCount(listOf(2000000, 1599999)),
        )
        // Homogeneous: all cores big.
        assertEquals(
            4,
            DictationPerf.bigCoreCount(
                listOf(2000000, 2000000, 2000000, 2000000),
            ),
        )
        assertNull(DictationPerf.bigCoreCount(emptyList()))
        assertNull(DictationPerf.bigCoreCount(listOf(2000000, 0)))
        assertNull(DictationPerf.bigCoreCount(listOf(-1)))
    }

    @Test
    fun detectBigCoresReadsSysfsShapeAndFailsSoft() {
        val root = Files.createTempDirectory("avatype-cpu").toFile()
        try {
            // Missing root / no cpu dirs -> null, never throws.
            assertNull(
                DictationPerf.detectBigCores(File(root, "nope")),
            )
            assertNull(DictationPerf.detectBigCores(root))

            fun cpu(index: Int, freq: String?) {
                val dir = File(root, "cpu$index/cpufreq")
                dir.mkdirs()
                if (freq != null) {
                    File(dir, "cpuinfo_max_freq").writeText(freq)
                }
            }
            // Non-cpu entries (cpufreq/, cpuidle/) are ignored.
            File(root, "cpufreq").mkdirs()
            cpu(0, "1800000\n")
            cpu(1, "1800000\n")
            cpu(2, "2400000\n")
            cpu(3, "2400000\n")
            assertEquals(2, DictationPerf.detectBigCores(root))

            // One unreadable core poisons the whole read: a
            // partial topology must not invent a budget.
            cpu(4, null)
            assertNull(DictationPerf.detectBigCores(root))
            cpu(4, "not-a-number")
            assertNull(DictationPerf.detectBigCores(root))
        } finally {
            root.deleteRecursively()
        }
    }
}

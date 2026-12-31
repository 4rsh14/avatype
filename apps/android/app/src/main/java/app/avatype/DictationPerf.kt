package app.avatype

import java.io.File

/**
 * Dictation performance mode (0.5.4): how much of the phone's CPU
 * dictation may use. Persisted by [AppPrefs] under the
 * `dictation_perf` key; the stored ids are the cross-platform
 * contract ("auto"/"low"/"balanced"/"max", same strings on
 * desktop and iOS).
 *
 * [AUTO] and [BALANCED] intentionally compute the same budget on
 * mobile today: auto is the recommended default that may gain
 * device-specific tuning later, balanced is the explicit
 * "thermal-friendly middle" choice. Keeping both ids stable now
 * means stored preferences and backups never need migration if
 * they diverge.
 */
enum class DictationPerfMode(val id: String) {
    AUTO("auto"),
    LOW("low"),
    BALANCED("balanced"),
    MAX("max"),
    ;

    companion object {
        /** Unknown/missing values fall back to [AUTO], never crash. */
        fun parse(raw: String?): DictationPerfMode {
            val normalized = raw?.trim()?.lowercase()
            return entries.firstOrNull { it.id == normalized } ?: AUTO
        }
    }
}

/**
 * Thread budgets for dictation, pure functions so the table is
 * JVM unit-testable (see DictationPerfTest).
 *
 * Engine threads (the `threads` argument of engine creation,
 * used by live streaming and batch transcription):
 * - low: min(2, processors) — battery/thermal saver.
 * - auto/balanced: the big-core count when detected, else
 *   processors/2, clamped to 2..4 and never above processors
 *   (a single-core device gets 1). On a Galaxy A52s class SoC
 *   (8 processors, 4 big) that is 4: the fast cores work, the
 *   little cores stay free for the UI and the rest of the phone,
 *   and sustained dictation does not pin every core.
 * - max: (big + 2) when detected, else max(processors - 1, 2), clamped
 *   to at most 6 and never above processors (A52s: 6). Faster
 *   final passes, more heat on long dictation.
 *
 * Long-dictation final-pass workers (parallel segment
 * transcription inside the core): low 1, auto/balanced 2,
 * max 3, capped by the segment count. Each worker runs its own
 * decode over shared weights, so worker count multiplies
 * activation memory, not model memory; 3 is the mobile ceiling.
 */
object DictationPerf {

    /**
     * Engine thread budget for [mode] on a device with
     * [processors] available processors and [bigCores] detected
     * big cores (null = unknown). An implausible [bigCores]
     * (outside 1..processors) is treated as unknown.
     */
    fun engineThreads(
        mode: DictationPerfMode,
        processors: Int,
        bigCores: Int?,
    ): Int {
        val procs = processors.coerceAtLeast(1)
        val big = bigCores?.takeIf { it in 1..procs }
        return when (mode) {
            DictationPerfMode.LOW -> minOf(2, procs)
            DictationPerfMode.AUTO, DictationPerfMode.BALANCED -> {
                val base = big ?: (procs / 2)
                base.coerceIn(2, 4).coerceAtMost(procs)
            }
            DictationPerfMode.MAX -> {
                val base = big?.plus(2) ?: maxOf(procs - 1, 2)
                base.coerceIn(1, 6).coerceAtMost(procs)
            }
        }
    }

    /**
     * Parallel segment workers for a long-dictation final pass
     * over [segmentCount] segments. Always at least 1 so callers
     * can size a pool with it even when nothing is pending.
     */
    fun longFinalWorkers(
        mode: DictationPerfMode,
        segmentCount: Int,
    ): Int {
        val base = when (mode) {
            DictationPerfMode.LOW -> 1
            DictationPerfMode.AUTO, DictationPerfMode.BALANCED -> 2
            DictationPerfMode.MAX -> 3
        }
        return minOf(base, segmentCount.coerceAtLeast(1))
    }

    /**
     * Big-core count from per-core maximum frequencies: cores
     * whose max freq is at least 80% of the fastest core's.
     * Null when the list is empty or any value is non-positive
     * (a partial/failed read must not invent a topology).
     * Integer math: freq * 5 >= max * 4.
     */
    fun bigCoreCount(maxFreqsKhz: List<Long>): Int? {
        if (maxFreqsKhz.isEmpty() || maxFreqsKhz.any { it <= 0 }) {
            return null
        }
        val fastest = maxFreqsKhz.max()
        return maxFreqsKhz.count { it * 5 >= fastest * 4 }
    }

    /**
     * Best-effort big-core detection from sysfs
     * (`cpuN/cpufreq/cpuinfo_max_freq`). Any failure — missing
     * files (some OEM kernels restrict cpufreq), unparsable
     * values, no cpu dirs — returns null and the caller falls
     * back to processors/2. Never throws.
     */
    fun detectBigCores(
        cpuRoot: File = File("/sys/devices/system/cpu"),
    ): Int? = runCatching {
        val cpuDirs = cpuRoot.listFiles()
            ?.filter { it.isDirectory && CPU_DIR.matches(it.name) }
            ?.sortedBy { it.name }
            .orEmpty()
        if (cpuDirs.isEmpty()) return null
        val freqs = cpuDirs.map { dir ->
            File(dir, "cpufreq/cpuinfo_max_freq")
                .readText().trim().toLong()
        }
        bigCoreCount(freqs)
    }.getOrNull()

    private val CPU_DIR = Regex("cpu\\d+")

    /** Detected once per process; topology does not change. */
    private val detectedBigCores: Int? by lazy { detectBigCores() }

    /** Engine threads for this device under [mode]. */
    fun currentEngineThreads(mode: DictationPerfMode): Int =
        engineThreads(
            mode,
            Runtime.getRuntime().availableProcessors(),
            detectedBigCores,
        )
}

package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** JVM tests for segment planning, limits and transcript merge. */
class ChunkMergeTest {
    @Test
    fun segmentPlanning() {
        assertEquals(30 * 16_000 * 2, SegmentPlanner.segmentBytes)
        assertEquals(2 * 16_000 * 2, SegmentPlanner.overlapBytes)
        assertTrue(SegmentPlanner.shouldEmit(SegmentPlanner.segmentBytes))
        assertTrue(!SegmentPlanner.shouldEmit(SegmentPlanner.segmentBytes - 1))
    }

    @Test
    fun recordingGuardLimits() {
        // Unlimited duration, under storage guard: keep going.
        assertNull(RecordingGuard.limitReached(10_000, 0, 1_000))
        // User max duration hit.
        assertEquals(
            RecordingLimitReason.MAX_DURATION,
            RecordingGuard.limitReached(300, 300, 1_000),
        )
        assertNull(RecordingGuard.limitReached(299, 300, 1_000))
        // Storage guard hit even when unlimited.
        assertEquals(
            RecordingLimitReason.STORAGE_GUARD,
            RecordingGuard.limitReached(
                10, 0, RecordingGuard.DEFAULT_STORAGE_GUARD_BYTES,
            ),
        )
        assertTrue(0 in RecordingGuard.DURATION_CHOICES_SECONDS)
        assertTrue(120 in RecordingGuard.DURATION_CHOICES_SECONDS)
    }

    @Test
    fun durationFormatting() {
        assertEquals("0:07", RecordingGuard.formatDuration(7))
        assertEquals("12:34", RecordingGuard.formatDuration(754))
        assertEquals("1:02:03", RecordingGuard.formatDuration(3723))
        assertEquals("0:00", RecordingGuard.formatDuration(-5))
    }

    @Test
    fun mergeRemovesOverlapWords() {
        assertEquals(
            "hello world this is a test",
            TranscriptMerge.merge("hello world this", "world this is a test"),
        )
        // Case/punctuation-insensitive boundary match; the
        // previous segment's punctuation form wins.
        assertEquals(
            "I am going home. now",
            TranscriptMerge.merge("I am going home.", "home now"),
        )
        // Persian boundary with ZWNJ words and punctuation.
        assertEquals(
            "من می‌خواهم بروم. خانه",
            TranscriptMerge.merge("من می‌خواهم بروم.", "بروم خانه"),
        )
        // Overlap word comes from the previous segment, so its
        // punctuation form wins at the boundary.
        assertEquals(
            "سلام دنیا چطوری؟",
            TranscriptMerge.merge("سلام دنیا", "دنیا، چطوری؟"),
        )
    }

    @Test
    fun mergeWithoutOverlapJoinsWithSpace() {
        assertEquals(
            "first part second part",
            TranscriptMerge.merge("first part", "second part"),
        )
        // No space before closing punctuation.
        assertEquals(
            "hello, world",
            TranscriptMerge.merge("hello", ", world"),
        )
        assertEquals("only", TranscriptMerge.merge("", "only"))
        assertEquals("only", TranscriptMerge.merge("only", ""))
        assertEquals("", TranscriptMerge.merge("", ""))
        // Next fully contained in previous tail: unchanged.
        assertEquals(
            "a b c",
            TranscriptMerge.merge("a b c", "b c"),
        )
    }

    @Test
    fun mergeAllFoldsSegments() {
        val merged = TranscriptMerge.mergeAll(
            listOf(
                "one two three four",
                "three four five six",
                "five six seven",
                "",
                "seven eight",
            ),
        )
        assertEquals("one two three four five six seven eight", merged)
    }
}

package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM unit tests for prefix-diff provisional sync (0.5.5):
 * minimal range edits, provisional vs committed, user-edit /
 * cursor-move detach, editor lifecycle, and recovery of the best
 * partial when the final decode fails or comes back empty.
 */
class TextSyncTest {

    // -- TextDiff ---------------------------------------------------

    @Test
    fun diffAppendOnlyKeepsWholePrefix() {
        val edit = TextDiff.diff("سلام", "سلام دنیا")
        assertEquals(4, edit.keepPrefix)
        assertEquals(0, edit.deleteCount)
        assertEquals(" دنیا", edit.insert)
        assertEquals(0, edit.keepSuffix)
    }

    @Test
    fun diffRevisionReplacesOnlyChangedMiddle() {
        // Streaming partial revises one word; prefix/suffix stay.
        val old = "the quick brown fox"
        val new = "the quick red fox jumps"
        val edit = TextDiff.diff(old, new)
        assertEquals(new, TextDiff.apply(old, edit))
        assertTrue(edit.keepPrefix >= "the quick ".length)
        assertTrue(edit.deleteCount < old.length)
    }

    @Test
    fun diffPersianZwnjRevision() {
        // Partial first writes a space, final form uses ZWNJ.
        val old = "می روم"
        val new = "می‌روم خانه"
        val edit = TextDiff.diff(old, new)
        assertEquals(new, TextDiff.apply(old, edit))
        assertEquals(2, edit.keepPrefix) // "می" kept, space replaced
    }

    @Test
    fun diffMixedPersianEnglish() {
        val old = "با Kotlin می‌نویسم"
        val new = "با Kotlin و Rust می‌نویسم"
        val edit = TextDiff.diff(old, new)
        assertEquals(new, TextDiff.apply(old, edit))
        assertTrue(edit.keepSuffix > 0)
    }

    @Test
    fun diffNeverSplitsSurrogatePair() {
        val old = "ok 😀 done"
        val new = "ok 😀😀 done"
        val edit = TextDiff.diff(old, new)
        assertEquals(new, TextDiff.apply(old, edit))
        // Boundary must not land inside the first emoji.
        val boundary = edit.keepPrefix
        assertFalse(
            boundary in 1 until old.length &&
                Character.isHighSurrogate(old[boundary - 1]) &&
                Character.isLowSurrogate(old[boundary]),
        )
    }

    @Test
    fun diffIdenticalAndEmpty() {
        assertTrue(TextDiff.diff("abc", "abc").isNoOp)
        assertEquals("abc", TextDiff.apply("", TextDiff.diff("", "abc")))
        assertEquals("", TextDiff.apply("abc", TextDiff.diff("abc", "")))
    }

    // -- ProvisionalTextSync ----------------------------------------

    @Test
    fun partialSequencePlansMinimalEdits() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        val first = sync.onPartial("سلام", "editor-a")
        assertTrue(first is SyncAction.WholeComposing)
        val second = sync.onPartial("سلام دنیا", "editor-a")
        assertTrue(second is SyncAction.RangeReplace)
        second as SyncAction.RangeReplace
        assertEquals(4, second.edit.keepPrefix)
        assertEquals(0, second.edit.deleteCount)
        // Duplicate partial is a no-op, not a rewrite.
        assertEquals(SyncAction.NoOp, sync.onPartial("سلام دنیا", "editor-a"))
        assertEquals("سلام دنیا", sync.bestPartial)
    }

    @Test
    fun fullRewriteFallsBackToWholeComposing() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("hello", "editor-a")
        val action = sync.onPartial("سلام", "editor-a")
        assertTrue(action is SyncAction.WholeComposing)
    }

    @Test
    fun committedBaselineNeverPlansWholeComposing() {
        // Editor refused composing region: whole-composing would
        // duplicate text, so even a rewrite stays a range replace.
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("hello", "editor-a")
        sync.noteComposingLost()
        val action = sync.onPartial("سلام", "editor-a")
        assertTrue(action is SyncAction.RangeReplace)
    }

    @Test
    fun editorChangeDetachesAndSavesOnly() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام", "editor-a")
        val action = sync.onPartial("سلام دنیا", "editor-b")
        assertTrue(action is SyncAction.SaveOnly)
        assertTrue(sync.isDetached)
        assertEquals(DetachReason.EDITOR_CHANGED, sync.detachReason)
        // Final is save-only too: never into the wrong field.
        val plan = sync.commitPlan("سلام دنیا!", hadError = false)
        assertTrue(plan.action is SyncAction.SaveOnly)
        assertEquals("سلام دنیا!", plan.text)
    }

    @Test
    fun userCursorMoveDetaches() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام دنیا", "editor-a")
        // Our own echo: candidates 10..19, cursor at end. No detach.
        assertFalse(sync.onSelectionReport(19, 19, 10, 19))
        assertFalse(sync.isDetached)
        // User taps into the middle of the span: detach.
        assertTrue(sync.onSelectionReport(12, 12, 10, 19))
        assertTrue(sync.isDetached)
        assertEquals(DetachReason.USER_EDIT, sync.detachReason)
        // Later partials never overwrite the user's text.
        assertTrue(
            sync.onPartial("متن جدید", "editor-a") is SyncAction.SaveOnly,
        )
    }

    @Test
    fun userEditChangingSpanLengthDetaches() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("hello world", "editor-a")
        assertFalse(sync.onSelectionReport(11, 11, 0, 11))
        // User typed a character: span grew beyond our provisional.
        assertTrue(sync.onSelectionReport(12, 12, 0, 12))
        assertTrue(sync.isDetached)
    }

    @Test
    fun unknownCandidatesNeverDetachOnSelectionAlone() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("hello", "editor-a")
        assertFalse(sync.onSelectionReport(0, 0, -1, -1))
        assertFalse(sync.isDetached)
    }

    @Test
    fun detachKeepsFieldTextAndCancelTouchesNothing() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام", "editor-a")
        assertEquals(
            SyncAction.FinishComposing,
            sync.detach(DetachReason.USER_EDIT),
        )
        assertEquals(SyncAction.NoOp, sync.cancelPlan())
    }

    @Test
    fun cancelClearsOnlyOwnProvisional() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام", "editor-a")
        assertEquals(SyncAction.ClearComposing, sync.cancelPlan())
        assertEquals("", sync.provisional)
    }

    // -- Final commit / recovery ------------------------------------

    @Test
    fun finalEqualToProvisionalJustFinishes() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام دنیا", "editor-a")
        val plan = sync.commitPlan("سلام دنیا", hadError = false)
        assertEquals(SyncAction.FinishComposing, plan.action)
        assertFalse(plan.recovered)
    }

    @Test
    fun finalDiffersByRangeEditNotDuplicate() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام دنیا", "editor-a")
        val plan = sync.commitPlan("سلام دنیا!", hadError = false)
        assertTrue(plan.action is SyncAction.RangeReplace)
        plan.action as SyncAction.RangeReplace
        assertEquals(
            "سلام دنیا!",
            TextDiff.apply("سلام دنیا", plan.action.edit),
        )
    }

    @Test
    fun decodeFailureKeepsBestPartial() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام", "editor-a")
        sync.onPartial("سلام دنیا", "editor-a")
        val plan = sync.commitPlan(null, hadError = true)
        assertEquals("سلام دنیا", plan.text)
        assertTrue(plan.recovered)
        assertEquals(SyncAction.FinishComposing, plan.action)
    }

    @Test
    fun emptyFinalKeepsBestPartial() {
        val resolved = DictationRecovery.resolveFinal("", "متن", false)
        assertEquals("متن", resolved.text)
        assertTrue(resolved.recovered)
    }

    @Test
    fun nothingHeardWhenNoPartialAndNoFinal() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        val plan = sync.commitPlan("", hadError = false)
        assertEquals("", plan.text)
        assertEquals(SyncAction.NoOp, plan.action)
    }

    @Test
    fun resetClearsLifecycleState() {
        val sync = ProvisionalTextSync()
        sync.begin("editor-a")
        sync.onPartial("سلام", "editor-a")
        sync.reset()
        assertEquals(ProvisionalTextSync.Phase.IDLE, sync.phase)
        assertEquals("", sync.bestPartial)
        assertEquals(SyncAction.NoOp, sync.onPartial("x", "editor-a"))
    }

    // -- NativeTextSyncDecision JSON (core FFI contract) -----------

    @Test
    fun nativeDecisionUpdateParsesUtf16Offsets() {
        val d = NativeTextSyncDecision.parse(
            """{"action":"update","revision":3,"update":{"char_start":5,""" +
                """"delete_chars":1,"byte_start":9,"delete_bytes":4,""" +
                """"utf16_start":5,"delete_utf16":2,"insert":"😃"}}""",
        )
        assertEquals(
            NativeTextSyncDecision.Update(5, 2, "😃"), d,
        )
    }

    @Test
    fun nativeDecisionKindsParse() {
        assertEquals(
            NativeTextSyncDecision.NoChange(true),
            NativeTextSyncDecision.parse(
                """{"action":"no_change","revision":1,"committed":true}""",
            ),
        )
        assertEquals(
            NativeTextSyncDecision.Fallback("editor_lost", "سلام"),
            NativeTextSyncDecision.parse(
                """{"action":"fallback","revision":2,""" +
                    """"reason":"editor_lost","text":"سلام"}""",
            ),
        )
        assertEquals(
            NativeTextSyncDecision.FrozenPreview("می‌روم"),
            NativeTextSyncDecision.parse(
                """{"action":"frozen_preview","revision":2,"text":"می‌روم"}""",
            ),
        )
        assertEquals(
            NativeTextSyncDecision.AppendNew(" خانه"),
            NativeTextSyncDecision.parse(
                """{"action":"append_new","revision":3,"text":" خانه"}""",
            ),
        )
        assertEquals(
            NativeTextSyncDecision.StaleIgnored,
            NativeTextSyncDecision.parse(
                """{"action":"stale_ignored","revision":3}""",
            ),
        )
    }

    @Test
    fun nativeDecisionEscapesAndMalformed() {
        // Escaped quote/newline and a \u surrogate pair in insert.
        val d = NativeTextSyncDecision.parse(
            "{\"action\":\"update\",\"revision\":1,\"update\":" +
                "{\"utf16_start\":0,\"delete_utf16\":0," +
                "\"insert\":\"a\\\"b\\n\\ud83d\\ude00\"}}",
        )
        assertEquals(
            NativeTextSyncDecision.Update(0, 0, "a\"b\n😀"), d,
        )
        assertEquals(null, NativeTextSyncDecision.parse("not json"))
        assertEquals(null, NativeTextSyncDecision.parse("{}"))
        assertEquals(
            null,
            NativeTextSyncDecision.parse(
                """{"action":"update","update":{"utf16_start":-1,""" +
                    """"delete_utf16":0,"insert":"x"}}""",
            ),
        )
    }
}

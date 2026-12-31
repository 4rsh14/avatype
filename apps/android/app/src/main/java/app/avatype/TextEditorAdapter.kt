package app.avatype

import android.view.inputmethod.InputConnection

/**
 * Android glue between [ProvisionalTextSync] (pure planning) and
 * the focused editor's [InputConnection] (0.5.5). UI thread only.
 *
 * How a minimal range update is applied: inside one batch edit,
 * select exactly the changed range of the provisional span,
 * commitText the replacement, then re-mark the whole span as
 * composing (setComposingRegion) and collapse the cursor to its
 * end. Editors that refuse setComposingRegion degrade to
 * committed-baseline mode: the text is correct and still managed
 * by range replacement, it just loses the composing underline.
 * Editors that cannot report a candidates range at all fall back
 * to whole-composing updates (the pre-0.5.5 behaviour), which is
 * always safe while a composing span exists.
 *
 * User-edit safety, two independent signals:
 * 1. onUpdateSelection reports (forwarded by the IME service):
 *    a candidates/selection state that cannot be our own edit
 *    detaches sync — see [ProvisionalTextSync.onSelectionReport].
 * 2. Content verification: once an editor has proven it returns
 *    composing text from getTextBeforeCursor (probed after the
 *    first partial), every later partial first checks the field
 *    still ends with our provisional text. A mismatch means the
 *    user (or the editor's autocorrect) changed it: detach and
 *    never overwrite. Editors that never return composing text
 *    simply never enable this check.
 *
 * Nothing here retries in a loop: a failed final commit gets at
 * most one whole-commit retry (only when a composing span makes
 * duplication impossible), then the caller saves the text to
 * history instead of losing it.
 */
class TextEditorAdapter(
    private val connection: () -> InputConnection?,
    private val editorKey: () -> String?,
) {
    val sync = ProvisionalTextSync()

    /** True while applying our own edit; selection echoes are ours. */
    private var applyingOwnEdit = false

    /** Editor proven to return composing text before the cursor. */
    private var contentVerification = false

    val bestPartial: String get() = sync.bestPartial
    val isDetached: Boolean get() = sync.isDetached
    val detachReason: DetachReason? get() = sync.detachReason

    /** Outcome of showing one partial. */
    enum class PartialResult {
        APPLIED,
        NO_OP,

        /** User/editor intervened; text now goes to preview/history. */
        DETACHED,

        /** No editor connection; caller keeps the preview only. */
        NO_EDITOR,
    }

    /** Outcome of the final commit. */
    sealed interface CommitOutcome {
        val text: String
        val recovered: Boolean

        data class Inserted(
            override val text: String,
            override val recovered: Boolean,
        ) : CommitOutcome

        /** Not inserted (detached / wrong field / rejected): save it. */
        data class SaveOnly(
            override val text: String,
            override val recovered: Boolean,
            val reason: DetachReason,
        ) : CommitOutcome

        data class NothingHeard(
            override val recovered: Boolean,
        ) : CommitOutcome {
            override val text: String = ""
        }
    }

    fun begin() {
        sync.begin(editorKey())
        contentVerification = false
    }

    /** Show [text] as the provisional span (minimal range update). */
    fun onPartial(text: String): PartialResult {
        if (sync.isDetached) {
            sync.onPartial(text, editorKey())
            return PartialResult.DETACHED
        }
        if (contentVerification && sync.provisional.isNotEmpty() &&
            !fieldEndsWith(sync.provisional)
        ) {
            detach(DetachReason.CONTENT_MISMATCH)
            sync.onPartial(text, editorKey())
            return PartialResult.DETACHED
        }
        return when (val action = sync.onPartial(text, editorKey())) {
            is SyncAction.NoOp -> PartialResult.NO_OP
            is SyncAction.SaveOnly -> PartialResult.DETACHED
            else -> if (apply(action)) {
                probeContentVerification()
                PartialResult.APPLIED
            } else {
                detach(DetachReason.EDITOR_REJECTED)
                PartialResult.DETACHED
            }
        }
    }

    /**
     * Forward an IME onUpdateSelection report. Returns true when
     * the user just intervened and sync detached (caller updates
     * status/preview; recording itself may continue save-only).
     */
    fun onSelectionReport(
        newSelStart: Int,
        newSelEnd: Int,
        candStart: Int,
        candEnd: Int,
    ): Boolean {
        if (applyingOwnEdit) return false
        val detachedNow = sync.onSelectionReport(
            newSelStart, newSelEnd, candStart, candEnd,
        )
        if (detachedNow) finishComposingQuietly()
        return detachedNow
    }

    /**
     * Land the final transcript (or the recovered best partial).
     * [hadError] marks a decode/fallback failure. The returned
     * outcome always carries the text so the caller can save it
     * whenever it was not inserted — never a silent discard.
     */
    fun commitFinal(finalText: String?, hadError: Boolean): CommitOutcome {
        val plan = sync.commitPlan(finalText, hadError)
        if (plan.text.isEmpty()) {
            if (plan.action is SyncAction.ClearComposing) apply(plan.action)
            return CommitOutcome.NothingHeard(plan.recovered)
        }
        return when (val action = plan.action) {
            is SyncAction.SaveOnly -> CommitOutcome.SaveOnly(
                plan.text, plan.recovered, action.reason,
            )
            is SyncAction.NoOp -> CommitOutcome.SaveOnly(
                plan.text, plan.recovered, DetachReason.EDITOR_REJECTED,
            )
            else -> {
                // Apply success means the text is in the field;
                // finishComposing is best-effort after that (some
                // editors report false when no span remains) and
                // must never trigger a duplicating retry.
                val landed = apply(action)
                if (landed) finishComposingQuietly()
                when {
                    landed -> CommitOutcome.Inserted(
                        plan.text, plan.recovered,
                    )
                    // One bounded retry, only when a composing span
                    // still exists so commitText replaces it rather
                    // than duplicating text already in the field.
                    !sync.committedBaseline && retryWholeCommit(plan.text) ->
                        CommitOutcome.Inserted(plan.text, plan.recovered)
                    else -> CommitOutcome.SaveOnly(
                        plan.text, plan.recovered,
                        DetachReason.EDITOR_REJECTED,
                    )
                }
            }
        }
    }

    /**
     * Explicit user cancel: remove our provisional span. After a
     * detach the span is the user's text and stays untouched.
     */
    fun cancel() {
        apply(sync.cancelPlan())
        sync.reset()
    }

    /**
     * Lifecycle end (input finished / window hidden) while the
     * same editor is still connected: keep the provisional text
     * in the field as committed text instead of deleting
     * recognized speech. Returns the best partial for history.
     */
    fun keepProvisionalAndReset(): String {
        if (!sync.isDetached && sync.provisional.isNotEmpty()) {
            finishComposingQuietly()
        }
        val best = sync.bestPartial
        sync.reset()
        return best
    }

    /**
     * Editor is gone or changed: never touch the new field.
     * Returns the best partial so the caller can save it.
     */
    fun abandonAndReset(): String {
        val best = sync.bestPartial
        sync.reset()
        return best
    }

    private fun detach(reason: DetachReason) {
        val action = sync.detach(reason)
        if (action is SyncAction.FinishComposing) finishComposingQuietly()
    }

    /** Execute one planned action. False = editor rejected it. */
    private fun apply(action: SyncAction): Boolean {
        val ic = connection() ?: return action is SyncAction.NoOp
        applyingOwnEdit = true
        try {
            return when (action) {
                is SyncAction.NoOp -> true
                is SyncAction.SaveOnly -> true
                is SyncAction.FinishComposing ->
                    runCatching { ic.finishComposingText() }
                        .getOrDefault(false)
                is SyncAction.ClearComposing -> runCatching {
                    ic.beginBatchEdit()
                    try {
                        if (sync.committedBaseline) {
                            // No composing span to clear: delete the
                            // managed baseline range explicitly.
                            val start = sync.candidatesStart
                            if (start >= 0) {
                                ic.setSelection(
                                    start,
                                    start + sync.bestPartial.length,
                                )
                                ic.commitText("", 1)
                            }
                        } else {
                            ic.setComposingText("", 1)
                            ic.finishComposingText()
                        }
                        true
                    } finally {
                        ic.endBatchEdit()
                    }
                }.getOrDefault(false)
                is SyncAction.WholeComposing -> runCatching {
                    ic.setComposingText(action.text, 1)
                }.getOrDefault(false)
                is SyncAction.RangeReplace ->
                    applyRangeReplace(ic, action)
            }
        } finally {
            applyingOwnEdit = false
        }
    }

    private fun applyRangeReplace(
        ic: InputConnection,
        action: SyncAction.RangeReplace,
    ): Boolean {
        val candStart = sync.candidatesStart
        if (candStart < 0) {
            // Editor never reported a composing range: whole
            // composing is the safe fallback while composing.
            if (sync.committedBaseline) return false
            return runCatching {
                ic.setComposingText(action.newText, 1)
            }.getOrDefault(false)
        }
        val edit = action.edit
        val rangeStart = candStart + edit.keepPrefix
        val rangeEnd = rangeStart + edit.deleteCount
        val newEnd = candStart + action.newText.length
        return runCatching {
            ic.beginBatchEdit()
            try {
                if (!ic.setSelection(rangeStart, rangeEnd)) return false
                if (!ic.commitText(edit.insert, 1)) return false
                if (ic.setComposingRegion(candStart, newEnd)) {
                    sync.noteCandidates(candStart, newEnd)
                } else {
                    // Text landed; only the underline is lost.
                    sync.noteComposingLost()
                    sync.noteCandidates(candStart, newEnd)
                }
                ic.setSelection(newEnd, newEnd)
                true
            } finally {
                ic.endBatchEdit()
            }
        }.getOrDefault(false)
    }

    private fun retryWholeCommit(text: String): Boolean {
        val ic = connection() ?: return false
        applyingOwnEdit = true
        try {
            return runCatching {
                ic.commitText(text, 1) && ic.finishComposingText()
            }.getOrDefault(false)
        } finally {
            applyingOwnEdit = false
        }
    }

    private fun finishComposingQuietly(): Boolean {
        val ic = connection() ?: return false
        applyingOwnEdit = true
        try {
            return runCatching { ic.finishComposingText() }
                .getOrDefault(false)
        } finally {
            applyingOwnEdit = false
        }
    }

    /**
     * Enable content verification only after this editor proves it
     * returns composing text; otherwise the check would detach on
     * every partial in editors that hide composing text.
     */
    private fun probeContentVerification() {
        if (contentVerification || sync.provisional.isEmpty()) return
        if (fieldEndsWith(sync.provisional)) contentVerification = true
    }

    private fun fieldEndsWith(text: String): Boolean {
        val ic = connection() ?: return false
        val before = runCatching {
            ic.getTextBeforeCursor(text.length, 0)?.toString()
        }.getOrNull() ?: return false
        return before.endsWith(text)
    }
}

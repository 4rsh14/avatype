package app.avatype

/**
 * Pure prefix/suffix-diff text synchronization for live dictation
 * (0.5.5). No Android types here: [TextEditorAdapter] applies the
 * actions this state machine plans, and JVM unit tests cover the
 * planning without an emulator.
 *
 * Model: while dictating, the field holds one *provisional* span
 * (the latest partial transcript, shown as composing text when the
 * editor supports it). Each new partial replaces only the changed
 * range of that span — common prefix and suffix are kept — instead
 * of rewriting the whole composing text on every poll. The final
 * transcript is planned the same way against the provisional span,
 * so partial -> final is also a minimal range edit, never a
 * duplicate insert.
 *
 * Safety rules encoded here:
 * - A partial/final for a different editor than the one dictation
 *   started in detaches instead of writing into the wrong field.
 * - A selection/candidates report that cannot be our own edit
 *   (user moved the cursor, typed, or edited the provisional text)
 *   detaches: the text already in the field becomes the user's and
 *   is never overwritten again. Later text is save-only (history /
 *   preview), never silently discarded.
 * - A missing/empty/error final keeps the best partial seen
 *   ([CommitPlan.recovered]) instead of deleting recognized text.
 * - Cancel clears only our own provisional span; after a detach it
 *   touches nothing.
 */
object TextDiff {
    /**
     * Minimal single-range edit turning `old` into `new`: keep
     * [keepPrefix] chars, delete [deleteCount], insert [insert],
     * keep [keepSuffix] chars. Prefix/suffix never split a UTF-16
     * surrogate pair, so emoji at the edit boundary stay whole.
     * ZWNJ (U+200C) is a single code unit and is treated like any
     * other character, which is correct for Persian partials whose
     * revision point is often exactly at a ZWNJ.
     */
    data class Edit(
        val keepPrefix: Int,
        val deleteCount: Int,
        val insert: String,
        val keepSuffix: Int,
    ) {
        val isNoOp: Boolean get() = deleteCount == 0 && insert.isEmpty()
        val isFullRewrite: Boolean
            get() = keepPrefix == 0 && keepSuffix == 0 && deleteCount > 0
    }

    fun diff(old: String, new: String): Edit {
        if (old == new) return Edit(old.length, 0, "", 0)
        var prefix = 0
        val maxPrefix = minOf(old.length, new.length)
        while (prefix < maxPrefix && old[prefix] == new[prefix]) prefix++
        // Do not split a surrogate pair at the prefix boundary.
        if (prefix > 0 && prefix < old.length &&
            Character.isHighSurrogate(old[prefix - 1]) &&
            Character.isLowSurrogate(old[prefix])
        ) {
            prefix--
        }
        var suffix = 0
        val maxSuffix = minOf(old.length - prefix, new.length - prefix)
        while (suffix < maxSuffix &&
            old[old.length - 1 - suffix] == new[new.length - 1 - suffix]
        ) {
            suffix++
        }
        // Do not split a surrogate pair at the suffix boundary.
        if (suffix > 0 && old.length - suffix > prefix &&
            Character.isLowSurrogate(old[old.length - suffix]) &&
            Character.isHighSurrogate(old[old.length - suffix - 1])
        ) {
            suffix--
        }
        return Edit(
            keepPrefix = prefix,
            deleteCount = old.length - prefix - suffix,
            insert = new.substring(prefix, new.length - suffix),
            keepSuffix = suffix,
        )
    }

    /** Apply [edit] to [old]; used by tests to prove diffs round-trip. */
    fun apply(old: String, edit: Edit): String =
        old.substring(0, edit.keepPrefix) + edit.insert +
            old.substring(edit.keepPrefix + edit.deleteCount)
}

/** Why provisional sync stopped writing into the field. */
enum class DetachReason {
    /** User moved the cursor or edited inside/around the span. */
    USER_EDIT,

    /** Focus moved to a different editor than dictation started in. */
    EDITOR_CHANGED,

    /** Editor content no longer ends with our provisional text. */
    CONTENT_MISMATCH,

    /** Editor rejected the incremental/whole update. */
    EDITOR_REJECTED,
}

/** One planned field operation. [TextEditorAdapter] executes these. */
sealed interface SyncAction {
    data object NoOp : SyncAction

    /** Replace the whole composing span (first partial, rewrites). */
    data class WholeComposing(val text: String) : SyncAction

    /** Replace only [edit]'s range inside the provisional span. */
    data class RangeReplace(val edit: TextDiff.Edit, val newText: String) : SyncAction

    /** Finalize the provisional span as-is (detach / keep text). */
    data object FinishComposing : SyncAction

    /** Remove our provisional span (explicit user cancel only). */
    data object ClearComposing : SyncAction

    /** Do not touch the field; caller saves [text] (history/preview). */
    data class SaveOnly(val text: String, val reason: DetachReason) : SyncAction
}

/**
 * Final-commit plan: [text] to land in the field (or save), whether
 * it is the recovered best partial rather than a real final
 * ([recovered]), and the [action] that lands it.
 */
data class CommitPlan(
    val text: String,
    val recovered: Boolean,
    val action: SyncAction,
)

/**
 * Decide what text a finished dictation yields. A real final wins;
 * an empty final or a decode error falls back to the best partial
 * the user already saw, so recognized text is never silently
 * discarded. Both empty means nothing was heard.
 */
object DictationRecovery {
    data class Resolved(val text: String, val recovered: Boolean)

    fun resolveFinal(
        finalText: String?,
        bestPartial: String,
        hadError: Boolean,
    ): Resolved = when {
        !finalText.isNullOrEmpty() -> Resolved(finalText, recovered = false)
        bestPartial.isNotEmpty() -> Resolved(bestPartial, recovered = true)
        else -> Resolved("", recovered = hadError)
    }
}

/**
 * Provisional-span state machine. UI-thread only (the IME and the
 * activity both drive it from their main thread).
 */
class ProvisionalTextSync {
    enum class Phase { IDLE, PROVISIONAL, DETACHED, DONE }

    var phase: Phase = Phase.IDLE
        private set

    /** Editor identity dictation started in; null when unknown. */
    var editorKey: String? = null
        private set

    /** Text currently representing the partial in the field. */
    var provisional: String = ""
        private set

    /** Longest/latest non-empty partial seen; the recovery text. */
    var bestPartial: String = ""
        private set

    var detachReason: DetachReason? = null
        private set

    /**
     * True when the editor would not keep a composing region, so
     * the span is technically committed text that we still manage
     * by range replacement until final/detach. Whole-composing
     * updates are unsafe in this mode (they would duplicate), so
     * planning stays range-only.
     */
    var committedBaseline: Boolean = false
        private set

    // Last selection/candidates the editor reported that matched
    // our own edit. -1 = unknown (editor does not report them).
    private var knownCandStart = -1
    private var knownCandEnd = -1

    val isDetached: Boolean get() = phase == Phase.DETACHED

    fun begin(editorKey: String?) {
        phase = Phase.PROVISIONAL
        this.editorKey = editorKey
        provisional = ""
        bestPartial = ""
        detachReason = null
        committedBaseline = false
        knownCandStart = -1
        knownCandEnd = -1
    }

    /**
     * Plan showing [text] as the new provisional span.
     * [currentEditorKey] is re-checked on every partial so a field
     * switch mid-dictation can never receive text.
     */
    fun onPartial(text: String, currentEditorKey: String?): SyncAction {
        if (text.isNotEmpty()) bestPartial = text
        return when (phase) {
            Phase.IDLE, Phase.DONE -> SyncAction.NoOp
            Phase.DETACHED -> SyncAction.SaveOnly(
                text, detachReason ?: DetachReason.USER_EDIT,
            )
            Phase.PROVISIONAL -> {
                if (editorKey != null && currentEditorKey != null &&
                    editorKey != currentEditorKey
                ) {
                    detach(DetachReason.EDITOR_CHANGED)
                    SyncAction.SaveOnly(text, DetachReason.EDITOR_CHANGED)
                } else {
                    planReplace(text)
                }
            }
        }
    }

    /**
     * Plan the final commit. [hadError] marks a decode/fallback
     * failure; with a best partial the plan still lands that text
     * and reports [CommitPlan.recovered].
     */
    fun commitPlan(finalText: String?, hadError: Boolean): CommitPlan {
        val resolved = DictationRecovery.resolveFinal(
            finalText, bestPartial, hadError,
        )
        val action = when {
            phase == Phase.DETACHED -> SyncAction.SaveOnly(
                resolved.text, detachReason ?: DetachReason.USER_EDIT,
            )
            phase != Phase.PROVISIONAL -> SyncAction.NoOp
            resolved.text.isEmpty() ->
                if (provisional.isEmpty()) SyncAction.NoOp
                else SyncAction.ClearComposing
            // Final equals the provisional span: it is already in
            // the field; just finalize it, never re-insert.
            resolved.text == provisional -> SyncAction.FinishComposing
            else -> planReplace(resolved.text)
        }
        if (phase == Phase.PROVISIONAL) phase = Phase.DONE
        return CommitPlan(resolved.text, resolved.recovered, action)
    }

    /**
     * Explicit user cancel: clear only our own provisional span.
     * After a detach the field text is the user's — touch nothing.
     */
    fun cancelPlan(): SyncAction {
        val action = when {
            phase == Phase.PROVISIONAL && provisional.isNotEmpty() ->
                SyncAction.ClearComposing
            else -> SyncAction.NoOp
        }
        phase = Phase.IDLE
        provisional = ""
        return action
    }

    /**
     * Stop writing into the field, keeping what is already there.
     * Returns the action that finalizes the span as-is, or NoOp
     * when there is nothing of ours in the field / the editor is
     * already gone (never touch a different field).
     */
    fun detach(reason: DetachReason): SyncAction {
        if (phase != Phase.PROVISIONAL) return SyncAction.NoOp
        phase = Phase.DETACHED
        detachReason = reason
        return if (provisional.isNotEmpty() &&
            reason != DetachReason.EDITOR_CHANGED
        ) {
            SyncAction.FinishComposing
        } else {
            SyncAction.NoOp
        }
    }

    /** Record that the editor kept no composing region. */
    fun noteComposingLost() {
        committedBaseline = true
        knownCandStart = -1
        knownCandEnd = -1
    }

    /** Record the candidates range after our own applied edit. */
    fun noteCandidates(candStart: Int, candEnd: Int) {
        knownCandStart = candStart
        knownCandEnd = candEnd
    }

    val candidatesStart: Int get() = knownCandStart
    val candidatesEnd: Int get() = knownCandEnd

    /**
     * Feed an editor selection report (IME onUpdateSelection).
     * Returns true when this report proves the user intervened and
     * sync has just detached. Reports consistent with our own span
     * (same candidates start, span length == provisional length,
     * cursor collapsed at the span end) are echoes and ignored.
     * When the editor reports no candidates range (-1), selection
     * alone proves nothing, so we do not detach on it; content
     * verification in the adapter covers those editors.
     */
    fun onSelectionReport(
        newSelStart: Int,
        newSelEnd: Int,
        candStart: Int,
        candEnd: Int,
    ): Boolean {
        if (phase != Phase.PROVISIONAL || provisional.isEmpty()) return false
        if (candStart < 0 || candEnd < candStart) return false
        val consistent = candEnd - candStart == provisional.length &&
            (knownCandStart < 0 || candStart == knownCandStart) &&
            newSelStart == candEnd && newSelEnd == candEnd
        if (consistent) {
            knownCandStart = candStart
            knownCandEnd = candEnd
            return false
        }
        detach(DetachReason.USER_EDIT)
        return true
    }

    /** Full reset between dictations (editor lifecycle end). */
    fun reset() {
        phase = Phase.IDLE
        editorKey = null
        provisional = ""
        bestPartial = ""
        detachReason = null
        committedBaseline = false
        knownCandStart = -1
        knownCandEnd = -1
    }

    private fun planReplace(newText: String): SyncAction {
        if (newText == provisional) return SyncAction.NoOp
        val edit = TextDiff.diff(provisional, newText)
        val action = when {
            provisional.isEmpty() && !committedBaseline ->
                SyncAction.WholeComposing(newText)
            edit.isFullRewrite && !committedBaseline ->
                SyncAction.WholeComposing(newText)
            else -> SyncAction.RangeReplace(edit, newText)
        }
        provisional = newText
        return action
    }
}

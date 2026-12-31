package app.avatype

import android.view.inputmethod.ExtractedTextRequest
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
 * 0.5.5 integration: when the core text synchronizer is available
 * ([Native.textSyncCreate] succeeds at [begin]), decisions come
 * from the Rust prefix-diff synchronizer instead: the adapter
 * tracks the region start in the editor, reads the region text
 * back before each hypothesis (extracted text / candidates range,
 * else a proven before-cursor probe, else null = unreadable) and
 * applies the returned update / no_change / fallback /
 * frozen_preview / append_new decision. If handle creation fails
 * (older core build without the symbols), the pure-Kotlin
 * [ProvisionalTextSync] path below runs unchanged. A native
 * failure mid-session detaches save-only rather than switching
 * planners mid-region, which could duplicate text.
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

    // -- Native (core) synchronizer state; handle 0 = Kotlin path. --
    private var nativeHandle = 0L

    /** Absolute editor offset where the managed region starts. */
    private var regionStart = -1

    /** Mirror of the region text the core believes is displayed. */
    private var regionText = ""
    private var nativeBestPartial = ""
    private var nativeFrozen = false
    private var nativeDetachReason: DetachReason? = null
    private var protectedPrefixLen = 0
    private var protectedSuffixLen = 0
    private var nativeCommittedBaseline = false
    private var lastCandStart = -1
    private var lastCandEnd = -1

    private val nativeActive: Boolean get() = nativeHandle != 0L

    val bestPartial: String
        get() = if (nativeActive) nativeBestPartial else sync.bestPartial
    val isDetached: Boolean
        get() = if (nativeActive) {
            nativeFrozen || nativeDetachReason != null
        } else {
            sync.isDetached
        }
    val detachReason: DetachReason?
        get() = if (nativeActive) {
            nativeDetachReason
                ?: if (nativeFrozen) DetachReason.USER_EDIT else null
        } else {
            sync.detachReason
        }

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
        resetNativeState(freeHandle = true)
        nativeHandle = try {
            Native.textSyncCreate()
        } catch (_: Throwable) {
            // Missing symbol / library: pure-Kotlin fallback.
            0L
        }
        if (nativeActive) {
            // Learn where the region will start from the cursor, so
            // even the first partial can be a true range update.
            regionStart = extractedSelectionStart() ?: -1
        }
    }

    /** Show [text] as the provisional span (minimal range update). */
    fun onPartial(text: String): PartialResult {
        if (nativeActive) return onPartialNative(text)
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
        if (nativeActive) {
            // Track the composing (candidates) range: it is the
            // exact region the editor holds, used to read the
            // region text back before the next hypothesis. A
            // report inconsistent with our region means the user
            // intervened; the core decides (freeze) from the
            // region text on the next apply, so do not pre-empt it
            // here — that is what frozen_preview/append_new are for.
            if (candStart >= 0 && candEnd >= candStart) {
                lastCandStart = candStart
                lastCandEnd = candEnd
                if (regionText.isNotEmpty() &&
                    candEnd - candStart == regionText.length
                ) {
                    if (newSelStart == candEnd && newSelEnd == candEnd) {
                        regionStart = candStart
                    } else if (nativeDetachReason == null && !nativeFrozen) {
                        // Cursor-only move (inside the span or away
                        // from its end) changes no text, so the core
                        // would see the region as in sync and the
                        // next partial would yank the cursor back to
                        // the span end. Honor the user's move like
                        // the Kotlin fallback: detach save-only.
                        nativeDetachReason = DetachReason.USER_EDIT
                        finishComposingQuietly()
                        return true
                    }
                }
            }
            return false
        }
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
        if (nativeActive) return commitFinalNative(finalText, hadError)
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
        if (nativeActive) {
            // Clear only our own region; after a freeze/detach the
            // field text is the user's and stays untouched.
            if (!nativeFrozen && nativeDetachReason == null &&
                regionText.isNotEmpty()
            ) {
                clearNativeRegion()
            }
            resetNativeState(freeHandle = true)
            sync.reset()
            return
        }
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
        if (nativeActive) {
            if (!nativeFrozen && nativeDetachReason == null &&
                regionText.isNotEmpty()
            ) {
                finishComposingQuietly()
            }
            val best = nativeBestPartial
            resetNativeState(freeHandle = true)
            sync.reset()
            return best
        }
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
        if (nativeActive) {
            val best = nativeBestPartial
            resetNativeState(freeHandle = true)
            sync.reset()
            return best
        }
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


    // -- Native (core) synchronizer path ---------------------------

    private fun resetNativeState(freeHandle: Boolean) {
        if (freeHandle && nativeHandle != 0L) {
            runCatching { Native.textSyncFree(nativeHandle) }
        }
        nativeHandle = 0L
        regionStart = -1
        regionText = ""
        nativeBestPartial = ""
        nativeFrozen = false
        nativeDetachReason = null
        protectedPrefixLen = 0
        protectedSuffixLen = 0
        nativeCommittedBaseline = false
        lastCandStart = -1
        lastCandEnd = -1
        pendingEditorRegion = null
    }

    private fun onPartialNative(text: String): PartialResult {
        if (text.isNotEmpty()) nativeBestPartial = text
        nativeDetachReason?.let { return PartialResult.DETACHED }
        if (editorChanged()) {
            nativeDetachReason = DetachReason.EDITOR_CHANGED
            return PartialResult.DETACHED
        }
        if (connection() == null) return PartialResult.NO_EDITOR
        val decision = nativeApply(kind = 0, text = text)
            ?: return nativeFailureDetach()
        return when (applyNativeDecision(decision, isFinal = false)) {
            NativeApply.APPLIED -> {
                probeNativeContentVerification()
                PartialResult.APPLIED
            }
            NativeApply.NO_OP -> PartialResult.NO_OP
            NativeApply.DETACHED -> PartialResult.DETACHED
            NativeApply.REJECTED -> {
                nativeDetachReason = DetachReason.EDITOR_REJECTED
                PartialResult.DETACHED
            }
        }
    }

    private fun commitFinalNative(
        finalText: String?,
        hadError: Boolean,
    ): CommitOutcome {
        val resolved = DictationRecovery.resolveFinal(
            finalText, nativeBestPartial, hadError,
        )
        nativeDetachReason?.let {
            return CommitOutcome.SaveOnly(resolved.text, resolved.recovered, it)
        }
        if (editorChanged()) {
            nativeDetachReason = DetachReason.EDITOR_CHANGED
            return CommitOutcome.SaveOnly(
                resolved.text, resolved.recovered,
                DetachReason.EDITOR_CHANGED,
            )
        }
        if (resolved.text.isEmpty()) {
            // Nothing heard: clear our provisional region via the
            // core (final "" deletes the hypothesis, keeps any
            // protected user text), unless frozen/detached.
            if (!nativeFrozen && regionText.isNotEmpty() &&
                connection() != null
            ) {
                nativeApply(kind = 2, text = "")?.let {
                    applyNativeDecision(it, isFinal = true)
                }
            }
            return CommitOutcome.NothingHeard(resolved.recovered)
        }
        if (connection() == null) {
            return CommitOutcome.SaveOnly(
                resolved.text, resolved.recovered,
                DetachReason.EDITOR_REJECTED,
            )
        }
        val decision = nativeApply(kind = 2, text = resolved.text)
            ?: run {
                nativeFailureDetach()
                return CommitOutcome.SaveOnly(
                    resolved.text, resolved.recovered,
                    DetachReason.EDITOR_REJECTED,
                )
            }
        return when (applyNativeDecision(decision, isFinal = true)) {
            NativeApply.APPLIED, NativeApply.NO_OP -> {
                finishComposingQuietly()
                CommitOutcome.Inserted(resolved.text, resolved.recovered)
            }
            NativeApply.DETACHED -> CommitOutcome.SaveOnly(
                resolved.text, resolved.recovered, DetachReason.USER_EDIT,
            )
            NativeApply.REJECTED -> {
                // One bounded retry, only while a composing span
                // makes duplication impossible (same rule as the
                // Kotlin path).
                if (!nativeCommittedBaseline && regionStart < 0 &&
                    retryWholeCommit(resolved.text)
                ) {
                    CommitOutcome.Inserted(resolved.text, resolved.recovered)
                } else {
                    CommitOutcome.SaveOnly(
                        resolved.text, resolved.recovered,
                        DetachReason.EDITOR_REJECTED,
                    )
                }
            }
        }
    }

    private fun editorChanged(): Boolean {
        val started = sync.editorKey
        val current = editorKey()
        return started != null && current != null && started != current
    }

    /** Native failure mid-session: detach save-only, keep the text. */
    private fun nativeFailureDetach(): PartialResult {
        nativeDetachReason = DetachReason.EDITOR_REJECTED
        finishComposingQuietly()
        return PartialResult.DETACHED
    }

    /**
     * Read the editor region back and feed one hypothesis to the
     * core. Null = native call/parse failed.
     */
    private fun nativeApply(
        kind: Int,
        text: String,
    ): NativeTextSyncDecision? {
        val editorRegion = readEditorRegion()
        noteProtected(editorRegion)
        val json = try {
            Native.textSyncApply(nativeHandle, kind, text, editorRegion)
        } catch (_: Throwable) {
            null
        } ?: return null
        val decision = NativeTextSyncDecision.parse(json) ?: return null
        // The core's displayed text after this decision, mirrored
        // here so the next read/apply knows the expected region.
        pendingEditorRegion = editorRegion
        return decision
    }

    // Region text as read for the in-flight decision (update
    // offsets are relative to it when the core adopted user text).
    private var pendingEditorRegion: String? = null

    private enum class NativeApply { APPLIED, NO_OP, DETACHED, REJECTED }

    private fun applyNativeDecision(
        decision: NativeTextSyncDecision,
        isFinal: Boolean,
    ): NativeApply {
        val ic = connection() ?: return NativeApply.REJECTED
        return when (decision) {
            is NativeTextSyncDecision.NoChange -> NativeApply.NO_OP
            is NativeTextSyncDecision.StaleIgnored -> NativeApply.NO_OP
            is NativeTextSyncDecision.FrozenPreview -> {
                nativeFrozen = true
                pendingEditorRegion?.let { regionText = it }
                finishComposingQuietly()
                NativeApply.DETACHED
            }
            is NativeTextSyncDecision.AppendNew -> {
                nativeFrozen = true
                pendingEditorRegion?.let { regionText = it }
                if (decision.text.isEmpty()) {
                    NativeApply.APPLIED
                } else if (appendAtRegionEnd(ic, decision.text)) {
                    NativeApply.APPLIED
                } else {
                    NativeApply.REJECTED
                }
            }
            is NativeTextSyncDecision.Fallback -> when (decision.reason) {
                "editor_lost" -> {
                    // Region is gone (cleared/new field content):
                    // insert the hypothesis as a fresh region at
                    // the cursor; never silently drop it.
                    val cursor = extractedSelectionStart()
                    val landed = commitAtCursor(ic, decision.text)
                    if (landed) {
                        regionText = decision.text
                        regionStart = cursor ?: -1
                        protectedPrefixLen = 0
                        protectedSuffixLen = 0
                        if (!isFinal && regionStart >= 0) {
                            markComposing(ic)
                        }
                        NativeApply.APPLIED
                    } else {
                        NativeApply.REJECTED
                    }
                }
                "committed_diverged" -> {
                    // Replace the whole managed region.
                    val landed = replaceWholeRegion(
                        ic, decision.text, isFinal,
                    )
                    if (landed) {
                        regionText = decision.text
                        protectedPrefixLen = 0
                        protectedSuffixLen = 0
                        NativeApply.APPLIED
                    } else {
                        NativeApply.REJECTED
                    }
                }
                else -> {
                    // user_edit: frozen; preview/save only.
                    nativeFrozen = true
                    pendingEditorRegion?.let { regionText = it }
                    finishComposingQuietly()
                    NativeApply.DETACHED
                }
            }
            is NativeTextSyncDecision.Update -> {
                val base = pendingEditorRegion ?: regionText
                val newRegion = applyUtf16Edit(base, decision)
                    ?: return NativeApply.REJECTED
                val landed = if (regionStart >= 0) {
                    applyNativeRangeReplace(ic, decision, newRegion, isFinal)
                } else if (isFinal) {
                    commitAtCursor(ic, newRegion)
                } else {
                    // Region start not learned yet (editor reports
                    // no candidates range): whole-composing with
                    // the core-computed region text is the safe op.
                    runCatching {
                        ic.setComposingText(newRegion, 1)
                    }.getOrDefault(false)
                }
                if (landed) {
                    regionText = newRegion
                    NativeApply.APPLIED
                } else {
                    NativeApply.REJECTED
                }
            }
        }
    }

    private fun applyUtf16Edit(
        base: String,
        update: NativeTextSyncDecision.Update,
    ): String? {
        val end = update.utf16Start + update.deleteUtf16
        if (update.utf16Start < 0 || end > base.length) return null
        return base.substring(0, update.utf16Start) + update.insert +
            base.substring(end)
    }

    /** Range-replace at regionStart + utf16 offsets (batch edit). */
    private fun applyNativeRangeReplace(
        ic: InputConnection,
        update: NativeTextSyncDecision.Update,
        newRegion: String,
        isFinal: Boolean,
    ): Boolean {
        val rangeStart = regionStart + update.utf16Start
        val rangeEnd = rangeStart + update.deleteUtf16
        val hypothesisEnd =
            regionStart + newRegion.length - protectedSuffixLen
        applyingOwnEdit = true
        try {
            return runCatching {
                ic.beginBatchEdit()
                try {
                    if (!ic.setSelection(rangeStart, rangeEnd)) {
                        return@runCatching false
                    }
                    if (!ic.commitText(update.insert, 1)) {
                        return@runCatching false
                    }
                    if (!isFinal) {
                        val composingStart = regionStart + protectedPrefixLen
                        if (!ic.setComposingRegion(
                                composingStart, hypothesisEnd,
                            )
                        ) {
                            // Text landed; only the underline is lost.
                            nativeCommittedBaseline = true
                        }
                    }
                    ic.setSelection(hypothesisEnd, hypothesisEnd)
                    true
                } finally {
                    ic.endBatchEdit()
                }
            }.getOrDefault(false)
        } finally {
            applyingOwnEdit = false
        }
    }

    private fun replaceWholeRegion(
        ic: InputConnection,
        text: String,
        isFinal: Boolean,
    ): Boolean {
        if (regionStart < 0) {
            return if (isFinal) {
                commitAtCursor(ic, text)
            } else {
                runCatching { ic.setComposingText(text, 1) }
                    .getOrDefault(false)
            }
        }
        applyingOwnEdit = true
        try {
            return runCatching {
                ic.beginBatchEdit()
                try {
                    if (!ic.setSelection(
                            regionStart, regionStart + regionText.length,
                        )
                    ) {
                        return@runCatching false
                    }
                    if (!ic.commitText(text, 1)) return@runCatching false
                    if (!isFinal) {
                        ic.setComposingRegion(
                            regionStart, regionStart + text.length,
                        )
                    }
                    ic.setSelection(
                        regionStart + text.length,
                        regionStart + text.length,
                    )
                    true
                } finally {
                    ic.endBatchEdit()
                }
            }.getOrDefault(false)
        } finally {
            applyingOwnEdit = false
        }
    }

    /** Append [text] after the frozen region as a new insertion. */
    private fun appendAtRegionEnd(
        ic: InputConnection,
        text: String,
    ): Boolean {
        applyingOwnEdit = true
        try {
            return runCatching {
                ic.beginBatchEdit()
                try {
                    ic.finishComposingText()
                    if (regionStart >= 0) {
                        val end = regionStart + regionText.length
                        ic.setSelection(end, end)
                    }
                    ic.commitText(text, 1)
                } finally {
                    ic.endBatchEdit()
                }
            }.getOrDefault(false)
        } finally {
            applyingOwnEdit = false
        }
    }

    private fun commitAtCursor(ic: InputConnection, text: String): Boolean {
        applyingOwnEdit = true
        try {
            return runCatching { ic.commitText(text, 1) }
                .getOrDefault(false)
        } finally {
            applyingOwnEdit = false
        }
    }

    private fun markComposing(ic: InputConnection) {
        applyingOwnEdit = true
        try {
            runCatching {
                ic.setComposingRegion(
                    regionStart, regionStart + regionText.length,
                )
            }
        } finally {
            applyingOwnEdit = false
        }
    }

    private fun clearNativeRegion() {
        val ic = connection() ?: return
        applyingOwnEdit = true
        try {
            runCatching {
                ic.beginBatchEdit()
                try {
                    if (regionStart >= 0) {
                        ic.setSelection(
                            regionStart, regionStart + regionText.length,
                        )
                        ic.commitText("", 1)
                    } else {
                        ic.setComposingText("", 1)
                        ic.finishComposingText()
                    }
                } finally {
                    ic.endBatchEdit()
                }
            }
        } finally {
            applyingOwnEdit = false
        }
    }

    /** Track user text the core adopts around the hypothesis. */
    private fun noteProtected(editorRegion: String?) {
        if (editorRegion == null || regionText.isEmpty()) return
        when {
            editorRegion.length > regionText.length &&
                editorRegion.startsWith(regionText) ->
                protectedSuffixLen = editorRegion.length - regionText.length
            editorRegion.length > regionText.length &&
                editorRegion.endsWith(regionText) ->
                protectedPrefixLen = editorRegion.length - regionText.length
        }
    }

    /**
     * What the editor region actually contains now, or null when
     * it cannot be read back (the core then trusts its own mirror).
     * Preference: extracted full text sliced by the candidates
     * range (exact composing region) or by regionStart (adopting
     * text the user appended between region end and cursor as
     * protected suffix); else a before-cursor read, trusted only
     * once this editor has proven it returns composing text.
     */
    private fun readEditorRegion(): String? {
        val ic = connection() ?: return null
        if (regionText.isEmpty()) return ""
        val extracted = runCatching {
            ic.getExtractedText(ExtractedTextRequest(), 0)
        }.getOrNull()
        val full = extracted?.text?.toString()
        if (extracted != null && full != null &&
            extracted.partialStartOffset == -1
        ) {
            if (lastCandStart >= 0 && lastCandEnd in lastCandStart..full.length) {
                regionStart = lastCandStart
                return full.substring(lastCandStart, lastCandEnd)
            }
            if (regionStart >= 0) {
                if (regionStart > full.length) return ""
                val regionEnd = regionStart + regionText.length
                val cursor = extracted.selectionStart
                val end = when {
                    // User appended after the region (cursor past
                    // its end): adopt the appended text so the
                    // core protects it.
                    cursor > regionEnd &&
                        full.startsWith(regionText, regionStart) ->
                        minOf(cursor, full.length)
                    else -> minOf(regionEnd, full.length)
                }
                return full.substring(regionStart, end)
            }
            return null
        }
        val before = runCatching {
            ic.getTextBeforeCursor(regionText.length, 0)?.toString()
        }.getOrNull() ?: return null
        return when {
            before == regionText -> before
            contentVerification -> before
            else -> null
        }
    }

    private fun extractedSelectionStart(): Int? {
        val ic = connection() ?: return null
        val extracted = runCatching {
            ic.getExtractedText(ExtractedTextRequest(), 0)
        }.getOrNull() ?: return null
        if (extracted.partialStartOffset != -1) return null
        return extracted.selectionStart.takeIf { it >= 0 }
    }

    private fun probeNativeContentVerification() {
        if (contentVerification || regionText.isEmpty()) return
        if (fieldEndsWith(regionText)) contentVerification = true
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

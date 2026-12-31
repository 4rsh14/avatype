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

/**
 * One decision from the core text synchronizer, as returned by
 * [Native.textSyncApply] (JSON, UTF-16 offsets for Android).
 * Mirrors core `SyncDecision`; see crates/avatype-core/src/text_sync.rs.
 */
sealed interface NativeTextSyncDecision {
    /** Apply one range replacement inside the managed region. */
    data class Update(
        val utf16Start: Int,
        val deleteUtf16: Int,
        val insert: String,
    ) : NativeTextSyncDecision

    /** Duplicate hypothesis; do nothing. [committed] = fully final. */
    data class NoChange(val committed: Boolean) : NativeTextSyncDecision

    /**
     * Minimal update is unsafe; [text] must still be delivered:
     * reason "editor_lost" = insert as a fresh region,
     * "committed_diverged" = replace the whole region,
     * "user_edit" = region frozen, preview/save only.
     */
    data class Fallback(val reason: String, val text: String) :
        NativeTextSyncDecision

    /** Region frozen after a user edit; preview only, do not write. */
    data class FrozenPreview(val text: String) : NativeTextSyncDecision

    /** Frozen region, dictation done: append [text] as a new insert. */
    data class AppendNew(val text: String) : NativeTextSyncDecision

    /** Stale hypothesis; ignore it. */
    data object StaleIgnored : NativeTextSyncDecision

    companion object {
        /**
         * Parse the FFI decision JSON. Pure Kotlin (no org.json, so
         * JVM unit tests cover it); returns null on any malformed
         * input, which the caller treats as a native failure.
         */
        fun parse(json: String): NativeTextSyncDecision? {
            val root = MiniJson.parse(json) as? Map<*, *> ?: return null
            return when (root["action"] as? String) {
                "update" -> {
                    val u = root["update"] as? Map<*, *> ?: return null
                    val start = (u["utf16_start"] as? Number)?.toInt()
                        ?: return null
                    val delete = (u["delete_utf16"] as? Number)?.toInt()
                        ?: return null
                    val insert = u["insert"] as? String ?: return null
                    if (start < 0 || delete < 0) null
                    else Update(start, delete, insert)
                }
                "no_change" -> NoChange(root["committed"] as? Boolean ?: false)
                "fallback" -> {
                    val reason = root["reason"] as? String ?: return null
                    val text = root["text"] as? String ?: return null
                    Fallback(reason, text)
                }
                "frozen_preview" ->
                    (root["text"] as? String)?.let { FrozenPreview(it) }
                "append_new" ->
                    (root["text"] as? String)?.let { AppendNew(it) }
                "stale_ignored" -> StaleIgnored
                else -> null
            }
        }
    }
}

/**
 * Minimal JSON reader for the FFI decision contract: objects,
 * strings (all escapes incl. \uXXXX surrogate pairs), numbers,
 * booleans and null. Not a general JSON library; malformed input
 * yields null instead of throwing.
 */
internal object MiniJson {
    fun parse(text: String): Any? {
        val p = Parser(text)
        val value = p.value() ?: return null
        p.ws()
        return if (p.atEnd()) value else null
    }

    private class Parser(private val s: String) {
        private var i = 0

        fun atEnd(): Boolean = i >= s.length

        fun ws() {
            while (i < s.length && s[i] in " \t\r\n") i++
        }

        fun value(): Any? {
            ws()
            if (i >= s.length) return null
            return when (s[i]) {
                '{' -> obj()
                '"' -> string()
                't' -> literal("true", true)
                'f' -> literal("false", false)
                'n' -> literal("null", Unit)
                else -> number()
            }
        }

        private fun literal(word: String, result: Any): Any? =
            if (s.startsWith(word, i)) {
                i += word.length
                if (result === Unit) null else result
            } else {
                null
            }

        private fun obj(): Map<String, Any?>? {
            i++ // '{'
            val out = mutableMapOf<String, Any?>()
            ws()
            if (i < s.length && s[i] == '}') {
                i++
                return out
            }
            while (true) {
                ws()
                val key = string() ?: return null
                ws()
                if (i >= s.length || s[i] != ':') return null
                i++
                // A JSON null value is stored as Kotlin null; a
                // malformed value also yields null, which the
                // decision parser then rejects on the fields it
                // requires, so the ambiguity is safe here.
                out[key] = value()
                ws()
                if (i >= s.length) return null
                when (s[i]) {
                    ',' -> i++
                    '}' -> {
                        i++
                        return out
                    }
                    else -> return null
                }
            }
        }

        private fun string(): String? {
            if (i >= s.length || s[i] != '"') return null
            i++
            val sb = StringBuilder()
            while (i < s.length) {
                val c = s[i++]
                when (c) {
                    '"' -> return sb.toString()
                    '\\' -> {
                        if (i >= s.length) return null
                        when (val e = s[i++]) {
                            '"', '\\', '/' -> sb.append(e)
                            'b' -> sb.append('\b')
                            'f' -> sb.append('\u000C')
                            'n' -> sb.append('\n')
                            'r' -> sb.append('\r')
                            't' -> sb.append('\t')
                            'u' -> {
                                if (i + 4 > s.length) return null
                                val hex = s.substring(i, i + 4)
                                val code = hex.toIntOrNull(16) ?: return null
                                // Appending UTF-16 units verbatim
                                // reassembles surrogate pairs.
                                sb.append(code.toChar())
                                i += 4
                            }
                            else -> return null
                        }
                    }
                    else -> sb.append(c)
                }
            }
            return null
        }

        private fun number(): Number? {
            val start = i
            if (i < s.length && s[i] == '-') i++
            while (i < s.length && s[i] in "0123456789.eE+-") i++
            if (i == start) return null
            return s.substring(start, i).toDoubleOrNull()
        }
    }
}

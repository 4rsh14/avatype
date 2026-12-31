package app.avatype

/**
 * Pure voice-dictation UX state (0.5.5): the states the recording
 * bar / keyboard must always distinguish, and speech-activity
 * detection from recorder RMS levels. No Android types, so JVM
 * unit tests cover it; [RecordingBar] only renders.
 */
enum class VoiceUxState {
    IDLE,
    LISTENING,
    PAUSED,
    PROCESSING,
    COMPLETED,
    ERROR,
}

/**
 * Speech vs silence from microphone RMS (0..1), with a hangover so
 * the indicator does not flicker between words. Deliberately
 * simple and allocation-free: it drives a text/dot indicator, not
 * a waveform analysis. Threshold is on raw RMS (speech at arm's
 * length is typically well above 0.02; room tone below it).
 */
class SpeechActivity(
    private val threshold: Float = DEFAULT_THRESHOLD,
    private val hangoverMs: Long = DEFAULT_HANGOVER_MS,
) {
    var isSpeaking: Boolean = false
        private set

    private var lastAboveThresholdMs: Long = Long.MIN_VALUE

    /**
     * Feed one level sample. Returns true when the speaking state
     * changed, so callers update views only on transitions.
     */
    fun update(rms: Float, nowMs: Long): Boolean {
        if (rms >= threshold) lastAboveThresholdMs = nowMs
        val speaking = nowMs - lastAboveThresholdMs <= hangoverMs &&
            lastAboveThresholdMs != Long.MIN_VALUE
        val changed = speaking != isSpeaking
        isSpeaking = speaking
        return changed
    }

    fun reset() {
        isSpeaking = false
        lastAboveThresholdMs = Long.MIN_VALUE
    }

    companion object {
        const val DEFAULT_THRESHOLD = 0.02f
        const val DEFAULT_HANGOVER_MS = 600L
    }
}

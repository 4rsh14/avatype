package app.avatype

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** JVM unit tests for speech-activity detection (0.5.5). */
class VoiceUxTest {

    @Test
    fun silenceStaysSilent() {
        val activity = SpeechActivity()
        assertFalse(activity.update(0.001f, 0))
        assertFalse(activity.update(0.01f, 500))
        assertFalse(activity.isSpeaking)
    }

    @Test
    fun speechDetectedAndHangoverBridgesWordGaps() {
        val activity = SpeechActivity()
        assertTrue(activity.update(0.2f, 0)) // transition to speaking
        assertTrue(activity.isSpeaking)
        // Brief gap between words: still speaking, no transition.
        assertFalse(activity.update(0.0f, 400))
        assertTrue(activity.isSpeaking)
        // Long silence past the hangover: transition back.
        assertTrue(activity.update(0.0f, 2_000))
        assertFalse(activity.isSpeaking)
    }

    @Test
    fun resetClearsState() {
        val activity = SpeechActivity()
        activity.update(0.5f, 0)
        activity.reset()
        assertFalse(activity.isSpeaking)
        assertFalse(activity.update(0.0f, 100))
    }
}

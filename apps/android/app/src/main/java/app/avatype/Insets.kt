package app.avatype

import android.app.Activity
import android.view.View
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

/**
 * Edge-to-edge helpers for targetSdk 37 (Android 17).
 *
 * Since targetSdk 35 the window is laid out behind the status and
 * navigation bars; at 36 the opt-out attribute stopped working.
 * Every activity therefore opts in explicitly with
 * [WindowCompat.setDecorFitsSystemWindows] and pads its content by
 * the system-bar (and display-cutout) insets, so nothing sits
 * under the bars in either gesture or 3-button navigation. The IME
 * input view gets the same treatment for its bottom row.
 */

/** Draw behind the system bars; pair with an insets listener. */
fun Activity.enableEdgeToEdge() {
    WindowCompat.setDecorFitsSystemWindows(window, false)
    // The bars are transparent over the app background, so icon
    // appearance must follow the chosen palette: dark icons on the
    // light theme, light icons on the dark theme (the manifest
    // default only covers dark).
    val lightBars = !AppPrefs.isDark(this)
    WindowInsetsControllerCompat(window, window.decorView).apply {
        isAppearanceLightStatusBars = lightBars
        isAppearanceLightNavigationBars = lightBars
    }
}

/**
 * Add the system-bar/cutout insets on top of this view's current
 * padding. Call once, after the base padding is set; the base
 * values are captured so repeated inset dispatches (rotation,
 * navigation-mode switch) never accumulate.
 */
fun View.applySystemBarInsets(
    left: Boolean = true,
    top: Boolean = true,
    right: Boolean = true,
    bottom: Boolean = true,
) {
    val baseLeft = paddingLeft
    val baseTop = paddingTop
    val baseRight = paddingRight
    val baseBottom = paddingBottom
    ViewCompat.setOnApplyWindowInsetsListener(this) { view, insets ->
        val bars = insets.getInsets(
            WindowInsetsCompat.Type.systemBars() or
                WindowInsetsCompat.Type.displayCutout(),
        )
        view.setPadding(
            baseLeft + if (left) bars.left else 0,
            baseTop + if (top) bars.top else 0,
            baseRight + if (right) bars.right else 0,
            baseBottom + if (bottom) bars.bottom else 0,
        )
        insets
    }
    ViewCompat.requestApplyInsets(this)
}

package os.a.harness.link

import android.os.Handler
import android.os.SystemClock

class Front(private val main: Handler, private val onLongAway: () -> Unit) {
    private val late = Runnable(onLongAway)
    private var started = 0
    private var leftAt = 0L
    private var longest = Long.MAX_VALUE

    val isShown get() = started > 0

    fun come(): Boolean {
        started++

        if (started > 1) {
            return false
        }

        main.removeCallbacks(late)

        if (SystemClock.elapsedRealtime() - leftAt >= longest) {
            onLongAway()
        }

        return true
    }

    fun leave(longestAway: Long): Boolean {
        started--

        if (started > 0) {
            return false
        }

        leftAt = SystemClock.elapsedRealtime()
        longest = longestAway
        main.postDelayed(late, longestAway)

        return true
    }
}

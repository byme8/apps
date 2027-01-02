package os.a.harness.link

import android.os.Handler
import os.a.harness.model.Connection

private const val LONGEST_SILENCE_MS = 4_000L

class Contact(private val main: Handler, private val onChange: () -> Unit) {
    var now: Connection = Connection.Connecting
        private set

    private var leftAt: Long? = null
    private var lostAt: Long? = null
    private val giveUp = Runnable { turn(Connection.Offline(lostAt)) }

    fun tryOn() {
        if (now == Connection.Live) {
            tryAnew()
        }
    }

    fun tryAnew() {
        turn(Connection.Connecting)
        main.postDelayed(giveUp, LONGEST_SILENCE_MS)
    }

    fun live() {
        if (now != Connection.Live) {
            turn(Connection.Live)
        }
    }

    fun refused(why: String) {
        turn(Connection.Refused(why))
    }

    fun leave() {
        leftAt = System.currentTimeMillis()
    }

    fun come() {
        leftAt = null

        if (now == Connection.Connecting || now is Connection.Offline) {
            tryAnew()
        }
    }

    fun forget() {
        main.removeCallbacks(giveUp)
        now = Connection.Connecting
        lostAt = null
    }

    private fun turn(next: Connection) {
        main.removeCallbacks(giveUp)

        if (next == Connection.Live) {
            lostAt = null
        } else if (now == Connection.Live) {
            lostAt = leftAt ?: System.currentTimeMillis()
        }

        now = next
        onChange()
    }
}

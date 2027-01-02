package os.a.harness.link

import android.os.Handler
import os.a.harness.remote.Mac

const val AGAIN_MS = 2_000L

class Saving(private val memory: Memory, private val main: Handler) {
    private var unsaved: Mac? = null
    private val again = Runnable(::write)

    fun save(mac: Mac) {
        unsaved = mac
        write()
    }

    fun forget() {
        unsaved = null
        memory.forgetMac()
    }

    private fun write() {
        val mac = unsaved ?: return

        main.removeCallbacks(again)

        memory.save(mac) { isSaved ->
            if (unsaved === mac) {
                if (isSaved) {
                    unsaved = null
                } else {
                    main.postDelayed(again, AGAIN_MS)
                }
            }
        }
    }
}

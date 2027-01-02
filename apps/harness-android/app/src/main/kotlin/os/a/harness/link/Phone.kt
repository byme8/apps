package os.a.harness.link

import android.content.Context
import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import os.a.harness.model.Connection
import os.a.harness.model.Pairing
import os.a.harness.model.Shown
import os.a.harness.remote.Mac
import os.a.harness.remote.RemoteEnd
import os.a.harness.remote.RemoteEvent
import os.a.harness.remote.RemoteLink

private const val LONGEST_AWAY_MS = 30_000L
private const val LONGEST_AWAY_PAIRING_MS = 5_000L

class Phone(context: Context) {
    var shown by mutableStateOf<Shown>(Shown.Opening)
        private set

    val field = TextFieldState()

    private val memory = Memory(context.noBackupFilesDir)
    private val main = Handler(Looper.getMainLooper())
    private val saving = Saving(memory, main)
    private val front = Front(main, ::close)
    private val name = deviceName(context)

    private val line = Line(main, ::hear)
    val reading = Reading(line)
    val sender = Sender(line, memory, main)
    private val contact = Contact(main, ::show)

    private var pairingKey: ByteArray? = null
    private var paired: Known.Paired? = null
    private var offered: String? = null
    private var isReading = false

    private val read = Runnable(::open)

    fun comeToFront() {
        if (!front.come()) {
            return
        }

        when (shown) {
            Shown.Opening, Shown.KeyRefused -> open()
            is Shown.Unpaired -> Unit
            is Shown.Paired -> {
                contact.come()
                reading.look(true)

                if (line.isOpen && contact.now == Connection.Live) line.tryNow() else connect()
            }
        }
    }

    fun leaveFront() {
        contact.leave()
        reading.look(false)
        sender.keepAll()

        val longest = if (pairingNow() == null) LONGEST_AWAY_MS else LONGEST_AWAY_PAIRING_MS

        if (front.leave(longest)) {
            main.removeCallbacks(read)
        }
    }

    fun offer(link: String) {
        offered = link
        takeOffered()
    }

    fun pair() {
        val link = field.text.toString()

        if (pairingNow() != null || shown !is Shown.Unpaired) {
            return
        }

        val mine = line.listen()
        shown = Shown.Unpaired(Pairing.Connecting)

        memory.keyToPair { key ->
            if (!line.isPresent(mine)) {
                return@keyToPair
            }

            if (key == null) {
                fail(NO_KEY)
            } else {
                pairingKey = key
                start { RemoteLink.pair(key, name, link, mine) }
            }
        }
    }

    fun cancel() {
        if (pairingNow() != null) {
            drop()
            shown = Shown.Unpaired(Pairing.Ready)
        }
    }

    private fun pairingNow(): Pairing? = (shown as? Shown.Unpaired)
        ?.pairing?.takeIf { it == Pairing.Connecting || it is Pairing.Waiting }

    private fun open() {
        if (isReading || !front.isShown) {
            return
        }

        isReading = true

        memory.read { known ->
            isReading = false

            when (known) {
                Known.Nobody -> shown = Shown.Unpaired(Pairing.Ready)
                Known.Lost -> fail(LOST)
                Known.Refused -> {
                    shown = Shown.KeyRefused
                    main.postDelayed(read, AGAIN_MS)
                }
                is Known.Paired -> {
                    paired = known
                    sender.belongTo(known.mac.key)
                    show()

                    if (front.isShown) {
                        connect()
                    }
                }
            }

            takeOffered()
        }
    }

    private fun takeOffered() {
        if (shown == Shown.Opening || shown == Shown.KeyRefused) {
            return
        }

        val link = offered ?: return

        offered = null

        if (shown is Shown.Unpaired && pairingNow() == null) {
            field.setTextAndPlaceCursorAtEnd(link)
            shown = Shown.Unpaired(Pairing.Ready)
        }
    }

    private fun connect() {
        val known = paired ?: return
        val mine = line.listen()

        contact.tryAnew()
        start { RemoteLink.known(known.key, name, known.mac, mine) }
    }

    private fun start(make: () -> RemoteLink) {
        line.open(make)?.let(::refuse)
    }

    private fun drop() {
        line.drop()
        pairingKey = null
    }

    private fun close() {
        val wasPairing = pairingNow() != null

        drop()

        if (wasPairing) {
            fail(LEFT)
        } else if (paired != null) {
            contact.tryOn()
        }
    }

    private fun hear(event: RemoteEvent) {
        when (event) {
            RemoteEvent.Connecting, RemoteEvent.Offline -> contact.tryOn()
            is RemoteEvent.Waiting -> {
                field.clearText()
                shown = Shown.Unpaired(Pairing.Waiting(event.digits))
            }
            is RemoteEvent.Live -> live(event.mac, event.run)
            is RemoteEvent.Threads, is RemoteEvent.Talk, is RemoteEvent.NotOpen -> {
                reading.hear(event)
                show()
            }
            is RemoteEvent.Done -> sender.done(event.id, event.end)
            is RemoteEvent.Ended -> end(event)
        }
    }

    private fun live(mac: Mac, run: String) {
        val key = paired?.key ?: pairingKey ?: return
        val isNew = paired?.mac != mac

        paired = Known.Paired(key, mac)
        line.watchList()
        reading.live()
        sender.live(mac.key, run)
        contact.live()
        show()

        if (isNew) {
            saving.save(mac)
        }
    }

    private fun end(ended: RemoteEvent.Ended) {
        if (ended.end == RemoteEnd.UNPAIRED && paired != null) {
            paired = null
            reading.forget()
            sender.forget()
            contact.forget()
            saving.forget()
        }

        refuse(ended.text)
    }

    private fun refuse(why: String) {
        drop()

        if (paired == null) {
            fail(why)
        } else {
            contact.refused(why)
        }
    }

    private fun fail(why: String) {
        drop()
        shown = Shown.Unpaired(Pairing.Failed(why))
    }

    private fun show() {
        val mac = paired?.mac ?: return

        shown = Shown.Paired(mac.name, contact.now, reading.sections)
    }
}

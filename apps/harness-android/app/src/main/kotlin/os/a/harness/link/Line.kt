package os.a.harness.link

import android.os.Handler
import os.a.harness.remote.OpenThread
import os.a.harness.remote.RemoteEvent
import os.a.harness.remote.RemoteEvents
import os.a.harness.remote.RemoteException
import os.a.harness.remote.RemoteLink

class Line(private val main: Handler, private val onEvent: (RemoteEvent) -> Unit) {
    private var listener: Listener? = null
    private var remote: RemoteLink? = null

    val isOpen get() = remote != null

    fun listen(): Listener {
        drop()

        return Listener().also { listener = it }
    }

    fun isPresent(one: Listener): Boolean = one === listener

    fun open(make: () -> RemoteLink): String? = try {
        remote = make()
        null
    } catch (e: RemoteException) {
        e.message.orEmpty()
    }

    fun drop() {
        listener = null
        remote?.close()
        remote = null
    }

    fun watchList() {
        remote?.watchList()
    }

    fun read(thread: OpenThread) {
        remote?.open(thread)
    }

    fun leave() {
        remote?.leave()
    }

    fun older() {
        remote?.older()
    }

    fun looking(isLooking: Boolean) {
        remote?.looking(isLooking)
    }

    fun send(thread: Long, message: Outgoing) {
        remote?.send(thread.toULong(), message.id, message.run, message.text)
    }

    fun tryNow() {
        remote?.tryNow()
    }

    inner class Listener : RemoteEvents {
        override fun happened(event: RemoteEvent) {
            main.post {
                if (isPresent(this)) {
                    onEvent(event)
                }
            }
        }
    }
}

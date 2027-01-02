package os.a.harness.link

import android.os.Handler
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import os.a.harness.model.SendResult
import os.a.harness.remote.SendEnd
import os.a.harness.remote.mostText
import os.a.harness.remote.newId

private const val LONGEST_ANSWER_MS = 10_000L
private const val RESULT_SHOWN_MS = 20_000L

private const val TOO_LONG = "The message is too long, so nothing was sent. Shorten it."
private const val NOT_KEPT =
    "The phone could not keep the message safely, so nothing was sent. Try again."

private class Owner(val mac: String)

private fun resultOf(end: SendEnd): SendResult = when (end) {
    SendEnd.Sent -> SendResult.Sent
    SendEnd.Steered -> SendResult.Steered
    is SendEnd.Queued -> SendResult.Queued(end.isHeld)
    is SendEnd.Refused -> SendResult.Refused(end.why)
}

class Sender(private val line: Line, private val memory: Memory, private val main: Handler) {
    private var owner: Owner? = null
    private var run: String? = null

    var isLoaded by mutableStateOf(false)
        private set

    var boxes by mutableStateOf(emptyList<Box>())
        private set

    fun boxOf(thread: Long): Box =
        boxes.find { it.thread == thread } ?: Box(thread).also { boxes = boxes + it }

    fun belongTo(mac: String) {
        if (owner?.mac != mac) {
            forget()
            load(Owner(mac).also { owner = it })
        }
    }

    fun live(mac: String, present: String) {
        belongTo(mac)
        run = present

        if (isLoaded) {
            settle(present)
        }
    }

    fun send(box: Box) {
        val present = run ?: return
        val text = box.field.text.toString()

        if (!isLoaded || box.outgoing != null || text.isBlank()) {
            return
        }

        if (text.toByteArray().size.toULong() > mostText()) {
            box.refuse(TOO_LONG)

            return
        }

        val message = Outgoing(newId(), present, text)

        box.start(message)

        write(box) { isKept ->
            if (box.outgoing === message) {
                if (isKept) {
                    box.isOnDisk = true
                    tell(box, message)
                } else {
                    box.comesBack(SendResult.Refused(NOT_KEPT))
                }
            }
        }

        later(LONGEST_ANSWER_MS) {
            if (box.outgoing === message) {
                box.isLate()
                keep(box)
            }
        }
    }

    fun done(id: String, end: SendEnd) {
        val box = boxes.find { it.outgoing?.id == id } ?: return
        val result = resultOf(end)

        if (result is SendResult.Refused) {
            box.comesBack(result)
        } else {
            box.isDone(result)
        }

        keep(box)

        if (result is SendResult.Queued) {
            val shown = box.sending

            later(RESULT_SHOWN_MS) {
                if (box.sending === shown) {
                    box.forgetResult()
                }
            }
        }
    }

    fun keep(box: Box) {
        if (isLoaded && box in boxes) {
            write(box) {}
        }
    }

    fun keepAll() = boxes.forEach(::keep)

    fun forget() {
        owner = null
        run = null
        isLoaded = false
        boxes = emptyList()
    }

    private fun load(mine: Owner) {
        memory.unsent(mine.mac) { found ->
            if (owner !== mine) {
                return@unsent
            }

            if (found == null) {
                later(AGAIN_MS) { load(mine) }
            } else {
                found.forEach { boxOf(it.thread).fill(it) }
                isLoaded = true
                keepAll()
                run?.let(::settle)
            }
        }
    }

    private fun settle(present: String) {
        boxes.forEach { box ->
            val message = box.outgoing ?: return@forEach

            if (message.run != present) {
                box.comesBack(SendResult.Unsure)
                keep(box)
            } else if (box.isOnDisk) {
                tell(box, message)
            }
        }
    }

    private fun tell(box: Box, message: Outgoing) {
        line.send(box.thread, message)
    }

    private fun write(box: Box, then: (Boolean) -> Unit) {
        val mine = owner ?: return
        val next = box.unsent()

        if (next == box.kept) {
            then(true)

            return
        }

        box.kept = next

        memory.keep(mine.mac, next) { isKept ->
            if (owner === mine) {
                then(isKept)

                if (!isKept && box.kept === next) {
                    box.kept = null
                    later(AGAIN_MS) { keep(box) }
                }
            }
        }
    }

    private fun later(wait: Long, act: () -> Unit) {
        val mine = owner

        main.postDelayed({ if (owner === mine) act() }, wait)
    }
}

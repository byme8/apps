package os.a.harness.link

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import os.a.harness.model.SendResult
import os.a.harness.model.Sending

private const val BETWEEN = "\n\n"

private fun joined(first: String, second: String): String =
    listOf(first, second).filter(String::isNotBlank).joinToString(BETWEEN)

class Box(val thread: Long) {
    val field = TextFieldState()

    var sending by mutableStateOf<Sending>(Sending.Idle)
        private set

    var outgoing: Outgoing? = null
        private set

    var isOnDisk = false
    var kept: Unsent? = Unsent(thread)

    private var isInField = false
    private var isUnsure = false
    private var seen = ""

    private val text get() = field.text.toString()

    fun hasText(): Boolean = field.text.isNotBlank() || sending is Sending.Late

    fun unsent() = Unsent(thread, typed(), isUnsure && typed().isNotBlank(), outgoing)

    fun fill(unsent: Unsent) {
        put(joined(unsent.typed, text))
        seen = text
        kept = unsent
        isUnsure = unsent.isUnsure
        outgoing = unsent.outgoing
        isOnDisk = outgoing != null

        sending = when {
            unsent.outgoing != null -> Sending.Late(unsent.outgoing.text)
            isUnsure -> Sending.Ended(SendResult.Unsure)
            else -> Sending.Idle
        }
    }

    fun start(message: Outgoing) {
        outgoing = message
        isOnDisk = false
        isInField = true
        isUnsure = false
        sending = Sending.Now
    }

    fun isLate() {
        val message = outgoing ?: return

        takeOut()
        sending = Sending.Late(message.text)
    }

    fun isDone(result: SendResult) {
        takeOut()
        outgoing = null
        end(result)
    }

    fun comesBack(result: SendResult) {
        val message = outgoing ?: return

        if (!isInField) {
            put(joined(message.text, text))
        }

        isInField = false
        outgoing = null
        isUnsure = result == SendResult.Unsure
        end(result)
    }

    fun refuse(why: String) = end(SendResult.Refused(why))

    fun edited() {
        val result = (sending as? Sending.Ended)?.result ?: return

        if (text != seen && (result != SendResult.Unsure || field.text.isBlank())) {
            forgetResult()
        }
    }

    fun forgetResult() {
        if (sending is Sending.Ended) {
            isUnsure = false
            sending = Sending.Idle
        }
    }

    private fun end(result: SendResult) {
        seen = text

        sending = if (result == SendResult.Sent || result == SendResult.Steered) {
            Sending.Idle
        } else {
            Sending.Ended(result)
        }
    }

    private fun typed(): String {
        val sent = outgoing?.text

        return if (isInField && sent != null) text.removePrefix(sent) else text
    }

    private fun takeOut() {
        if (isInField) {
            put(typed())
            isInField = false
        }
    }

    private fun put(next: String) {
        if (next != text) {
            field.setTextAndPlaceCursorAtEnd(next)
        }
    }
}

package os.a.harness

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import os.a.harness.conversation.Writing
import os.a.harness.link.Box
import os.a.harness.link.Sender
import os.a.harness.model.Notice
import os.a.harness.model.Section
import os.a.harness.model.SendResult
import os.a.harness.model.Sending
import os.a.harness.model.ThreadFact
import kotlin.time.Duration.Companion.milliseconds

private val Pause = 500.milliseconds

@Composable
internal fun writingIn(thread: Long, sender: Sender): Writing {
    val box = remember(thread, sender) { sender.boxOf(thread) }

    LaunchedEffect(box) {
        snapshotFlow { box.field.text.toString() }.collectLatest {
            box.edited()
            delay(Pause)
            sender.keep(box)
        }
    }

    DisposableEffect(box) {
        onDispose { sender.keep(box) }
    }

    return Writing(
        text = box.field,
        sending = box.sending,
        isReady = sender.isLoaded && box.sending !is Sending.Late,
        onSend = { sender.send(box) },
    )
}

private fun reasonOf(box: Box, isListed: Boolean): String? = when (val sending = box.sending) {
    is Sending.Late -> "Your message has no answer yet"
    is Sending.Ended -> when (sending.result) {
        is SendResult.Refused -> "Your message was not sent"
        SendResult.Unsure -> "Your message may not have been sent"
        else -> null
    }
    else -> "Your text was not sent".takeIf { !isListed && box.hasText() }
}

internal fun noticeOf(boxes: List<Box>, sections: List<Section>?): Notice? {
    val threads = sections?.flatMap(Section::threads)?.associateBy(ThreadFact::id)

    val all = boxes.mapNotNull { box ->
        val fact = threads?.get(box.thread)
        val reason = reasonOf(box, isListed = threads == null || fact != null)

        reason?.let { Notice(box.thread, it, fact?.title ?: "A thread that is not in the list") }
    }

    return all.firstOrNull()?.copy(others = all.size - 1)
}

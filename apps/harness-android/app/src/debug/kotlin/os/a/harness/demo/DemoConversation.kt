package os.a.harness.demo

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import os.a.harness.conversation.ConversationScreen
import os.a.harness.conversation.Writing
import os.a.harness.model.Connection
import os.a.harness.model.Conversation
import os.a.harness.model.Row
import os.a.harness.model.SendResult
import os.a.harness.model.Sending
import kotlin.time.Duration.Companion.milliseconds

private const val STEP = 4
private const val AFTER_ALL = 1_000L
private val Beat = 50.milliseconds
private val Journey = 700.milliseconds

private fun talkOf(thread: Long, now: Long, length: Int): Conversation = when (thread) {
    TALK -> finishedTalk(now)
    REQUEST -> askingTalk(now)
    OPENING -> openingTalk(now)
    EARLIER -> longTalk(now, length)
    QUEUED -> queuedTalk(now)
    HELD -> queuedTalk(now).copy(id = HELD)
    LATE, UNSURE -> finishedTalk(now).copy(id = thread)
    REFUSED -> finishedTalk(now).copy(id = REFUSED)
    TROUBLE -> troubledTalk(now)
    STREAM -> growingTalk(now, length)
    else -> finishedTalk(now).copy(id = thread, title = "Thread $thread", entries = emptyList())
}

@Composable
internal fun DemoConversation(
    thread: Long,
    now: Long,
    connection: Connection,
    message: TextFieldState,
    onBack: () -> Unit,
    threads: Set<Long>,
    onThread: (Long) -> Unit,
) {
    val scope = rememberCoroutineScope()
    var length by remember { mutableIntStateOf(if (thread == EARLIER) PAGE else STEP) }
    var said by remember { mutableStateOf(emptyList<Row>()) }
    var sending by remember { mutableStateOf(firstSendingOf(thread)) }

    LaunchedEffect(thread) {
        while (thread == STREAM && length < Growing.length) {
            delay(Beat)
            length += STEP
        }
    }

    val talk = talkOf(thread, now, length)
    val added = entriesOf(said).map { it.copy(key = it.key + AFTER_ALL) }

    ConversationScreen(
        conversation = talk.copy(connection = connection, entries = talk.entries + added),
        writing = Writing(message, sending, isReady = sending !is Sending.Late) {
            scope.launch {
                sending = Sending.Now
                delay(Journey)
                val result = resultOf(thread)

                if (result !is SendResult.Refused) {
                    said = said + sentText(message.text.toString(), result)
                    message.clearText()
                }

                sending = Sending.Ended(result)
            }
        },
        onBack = onBack,
        onEarlier = {
            scope.launch {
                delay(Journey)
                length = (length + PAGE).coerceAtMost(LONG)
            }
        },
        threads = threads,
        onThread = onThread,
    )
}

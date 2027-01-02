package os.a.harness

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import os.a.harness.conversation.ConversationScreen
import os.a.harness.link.Reading
import os.a.harness.link.Sender
import os.a.harness.model.Conversation
import os.a.harness.model.Section
import os.a.harness.model.Shown
import os.a.harness.model.Talk
import os.a.harness.threads.ThreadsScreen

private fun idsIn(sections: List<Section>?): Set<Long> =
    sections.orEmpty().flatMapTo(HashSet()) { section -> section.threads.map { it.id } }

private fun Talk.shownAs(id: Long, shown: Shown.Paired) = Conversation(
    id = id,
    title = title ?: "Thread",
    agent = agent.orEmpty(),
    connection = shown.connection,
    entries = entries,
    standing = standing,
    hasEarlier = hasEarlier,
    whyClosed = whyClosed,
)

@Composable
fun PairedScreen(shown: Shown.Paired, reading: Reading, sender: Sender) {
    val kept = rememberSaveableStateHolder()
    var isNeedsMe by rememberSaveable { mutableStateOf(false) }
    var opened by rememberSaveable { mutableStateOf(emptyList<Long>()) }
    val open = opened.lastOrNull()
    val listed = remember(shown.threads) { idsIn(shown.threads) }

    fun go(next: List<Long>) {
        (opened - next.toSet()).forEach(kept::removeState)
        opened = next
        reading.show(next)
    }

    fun back() = go(opened.dropLast(1))

    LaunchedEffect(reading) { reading.show(opened) }
    BackHandler(enabled = open != null, onBack = ::back)

    if (open == null) {
        kept.SaveableStateProvider("threads") {
            ThreadsScreen(
                mac = shown.mac,
                sections = shown.threads,
                connection = shown.connection,
                notice = noticeOf(sender.boxes, shown.threads),
                isNeedsMe = isNeedsMe,
                onNeedsMe = { isNeedsMe = it },
                onOpen = { go(listOf(it)) },
            )
        }
    } else {
        kept.SaveableStateProvider(open) {
            ConversationScreen(
                conversation = (reading.talkOf(open) ?: Talk()).shownAs(open, shown),
                writing = writingIn(open, sender),
                onBack = ::back,
                onEarlier = reading::older,
                threads = listed,
                onThread = { go(opened - it + it) },
            )
        }
    }
}

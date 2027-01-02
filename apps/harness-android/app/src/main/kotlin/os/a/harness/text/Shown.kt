package os.a.harness.text

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.withContext
import os.a.harness.model.Conversation
import os.a.harness.model.Entry
import os.a.harness.model.Row
import os.a.harness.model.Voice
import os.a.kit.markdown.Block

class Shown(val entry: Entry, val blocks: List<Block>)

private class Texts {
    private val growing = HashMap<Long, GrowingText>()
    private var before = emptyMap<Long, Shown>()

    fun read(conversation: Conversation): List<Shown> {
        val entries = conversation.entries
        val open = if (conversation.standing.isInTurn) entries.lastOrNull()?.key else null
        val shown = entries.map { read(it, isEnded = it.key != open) }

        before = shown.associateBy { it.entry.key }
        growing.keys.retainAll(before.keys)

        return shown
    }

    private fun read(entry: Entry, isEnded: Boolean): Shown {
        val row = entry.row
        val isMarkdown = row is Row.Text && row.voice == Voice.Agent

        val blocks = if (isMarkdown) {
            growing.getOrPut(entry.key, ::GrowingText).read(row.text, isEnded)
        } else {
            emptyList()
        }

        val old = before[entry.key]

        return if (old != null && old.entry == entry && old.blocks === blocks) {
            old
        } else {
            Shown(entry, blocks)
        }
    }
}

@Composable
fun shownOf(conversation: Conversation): List<Shown>? {
    val latest by rememberUpdatedState(conversation)

    val shown by produceState<List<Shown>?>(null) {
        val texts = Texts()

        snapshotFlow { latest }.conflate().collect {
            value = withContext(Dispatchers.Default) { texts.read(it) }
        }
    }

    return shown
}

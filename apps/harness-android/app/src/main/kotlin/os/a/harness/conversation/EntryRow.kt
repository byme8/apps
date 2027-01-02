package os.a.harness.conversation

import android.content.Context
import android.text.format.DateFormat
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import os.a.harness.model.Receipt
import os.a.harness.model.Row
import os.a.harness.model.Voice
import os.a.harness.text.Shown
import os.a.kit.markdown.Links
import os.a.kit.markdown.MarkdownView
import os.a.kit.talk.Divider
import os.a.kit.talk.Notice
import os.a.kit.talk.Thought
import os.a.kit.talk.UserMessage
import java.util.Date

private fun footOf(row: Row.Text, context: Context): String? {
    val word = when (row.receipt) {
        Receipt.Waiting -> "Not delivered yet"
        Receipt.Delivered -> "Delivered"
        null -> null
    }
    val time = row.at?.let { DateFormat.getTimeFormat(context).format(Date(it)) }

    return listOfNotNull(word, time).joinToString(" · ").ifEmpty { null }
}

@Composable
internal fun EntryRow(
    shown: Shown,
    isInTurn: Boolean,
    isOpen: Boolean,
    onToggle: () -> Unit,
    links: Links,
) {
    when (val row = shown.entry.row) {
        is Row.Text -> TextRow(row, shown, isOpen, onToggle, links)
        is Row.Line -> Divider(row.line, text = row.text, isOpen = isOpen, onToggle = onToggle)
        is Row.Tool -> ToolRow(row, isInTurn)
        is Row.Plan -> PlanCard(row.steps)
        is Row.Page -> PageCard(row.title)
        Row.Unknown -> Notice("Shown in a newer version")
    }
}

@Composable
private fun TextRow(
    row: Row.Text,
    shown: Shown,
    isOpen: Boolean,
    onToggle: () -> Unit,
    links: Links,
) {
    when (row.voice) {
        Voice.User -> UserMessage(
            text = row.text,
            from = row.from,
            foot = footOf(row, LocalContext.current),
        )
        Voice.Agent -> MarkdownView(shown.blocks, links)
        Voice.Thought -> Thought(row.text, isOpen, onToggle)
        Voice.Note -> Notice(row.text)
        Voice.Fork -> Divider(row.text)
    }
}

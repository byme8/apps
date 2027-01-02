package os.a.harness.conversation

import androidx.compose.runtime.Composable
import os.a.harness.model.Asks
import os.a.harness.model.Outcome
import os.a.harness.model.Row
import os.a.harness.model.ToolKind
import os.a.kit.talk.Tone
import os.a.kit.talk.ToolLine
import os.a.kit.R as KitR

private fun iconOf(kind: ToolKind): Int = when (kind) {
    ToolKind.Read -> KitR.drawable.kit_eye
    ToolKind.Edit -> KitR.drawable.kit_pen
    ToolKind.Delete -> KitR.drawable.kit_trash
    ToolKind.Move -> KitR.drawable.kit_move
    ToolKind.Search, ToolKind.LookUp -> KitR.drawable.kit_search
    ToolKind.Execute -> KitR.drawable.kit_terminal
    ToolKind.Think -> KitR.drawable.kit_brain
    ToolKind.Fetch -> KitR.drawable.kit_globe
    ToolKind.Question -> KitR.drawable.kit_question
    ToolKind.Thread -> KitR.drawable.kit_talk
    ToolKind.SwitchMode, ToolKind.Other -> KitR.drawable.kit_wrench
}

private fun wordOf(tool: Row.Tool, isInTurn: Boolean): String? = when (tool.asks) {
    Asks.Permission -> "Needs permission"
    Asks.Question -> "Needs an answer"
    null -> when (tool.outcome) {
        Outcome.Running -> if (isInTurn) null else "Not finished"
        Outcome.Done, Outcome.Unknown -> null
        Outcome.Failed -> "Failed"
        Outcome.Declined -> "Declined"
        Outcome.Rejected -> "Rejected"
        Outcome.Withdrawn -> "Withdrawn"
        Outcome.Cancelled -> "Cancelled"
    }
}

private fun toneOf(tool: Row.Tool): Tone = when {
    tool.asks == Asks.Permission -> Tone.Permission
    tool.asks == Asks.Question -> Tone.Question
    tool.outcome == Outcome.Failed -> Tone.Bad
    else -> Tone.Quiet
}

@Composable
internal fun ToolRow(tool: Row.Tool, isInTurn: Boolean) {
    val title = tool.title.replace('\n', ' ')

    ToolLine(
        icon = iconOf(tool.kind),
        text = listOfNotNull(title, tool.path).joinToString(" "),
        added = tool.added,
        removed = tool.removed,
        word = wordOf(tool, isInTurn),
        tone = toneOf(tool),
        isBusy = isInTurn && tool.outcome == Outcome.Running,
    )
}

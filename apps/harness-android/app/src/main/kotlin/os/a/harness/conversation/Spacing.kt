package os.a.harness.conversation

import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import os.a.harness.model.Row
import os.a.harness.model.Voice

internal val FirstSpace = 24.dp
private val Turn = 44.dp
private val Between = 8.dp
private val Text = 2.dp

private fun isOfUser(row: Row): Boolean = row is Row.Text && row.voice == Voice.User

private fun standsApart(row: Row): Boolean =
    isOfUser(row) || row is Row.Line || (row is Row.Text && row.voice == Voice.Fork)

private fun padOf(row: Row): Dp = if (row is Row.Text && !standsApart(row)) Text else 0.dp

internal fun spaceAboveLine(before: Row): Dp =
    if (isOfUser(before)) Turn else Between + padOf(before)

internal fun spaceBelow(row: Row, after: Row?): Dp {
    if (after == null) {
        return 0.dp
    }

    val gap = if (standsApart(row) || standsApart(after)) Turn else Between

    return gap + padOf(row) + padOf(after)
}

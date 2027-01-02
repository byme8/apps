package os.a.harness.conversation

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import os.a.harness.model.Connection
import os.a.harness.model.Conversation
import os.a.harness.model.Phase
import os.a.harness.model.SendResult
import os.a.harness.model.Sending
import os.a.kit.controls.Words
import os.a.kit.talk.MessageBox
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Type

private const val LATE_LINES = 2
private const val NO_ANSWER = "Your Mac has not answered yet. This message stays on the phone until it does:"
private const val HELD = "Waits on the Mac until Send next is pressed there"
private const val UNSURE = "May not have been sent. Look in the thread before you send it again."

private fun whyRefused(sending: Sending): String? {
    val ended = sending as? Sending.Ended

    return (ended?.result as? SendResult.Refused)?.why
}

@Composable
internal fun Bottom(conversation: Conversation, writing: Writing) {
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom)
    val isLive = conversation.connection == Connection.Live
    val standing = conversation.standing
    val asked = standing.requests.firstOrNull()

    Column(
        modifier = Modifier
            .windowInsetsPadding(edges)
            .padding(horizontal = Space.InsetPad, vertical = Space.InsetPadY),
        verticalArrangement = Arrangement.spacedBy(Space.InsetPadY),
    ) {
        if (asked != null) {
            key(asked.opening, asked.number) {
                RequestCard(asked, standing.requests.size - 1, Modifier.weight(1f, fill = false))
            }
        } else if (isLive && standing.status != null) {
            SmallLine(standing.status)
        }

        val whyClosed = conversation.whyClosed.takeIf { conversation.entries.isNotEmpty() }

        if (whyClosed != null && whyClosed != whyRefused(writing.sending)) {
            SmallLine(whyClosed)
        }

        if (writing.sending is Sending.Late || writing.sending is Sending.Ended) {
            val scroll = rememberScrollState()

            Column(Modifier.weight(1f, fill = false).verticalScroll(scroll)) {
                SendLine(writing.sending)
            }
        }

        MessageBox(
            state = writing.text,
            hint = "Message ${conversation.agent}",
            onSend = writing.onSend,
            canSend = isLive && writing.isReady && standing.phase != Phase.Loading,
            isSending = writing.sending == Sending.Now,
        )
    }
}

@Composable
private fun SendLine(sending: Sending) {
    when (sending) {
        Sending.Idle, Sending.Now -> Unit
        is Sending.Late -> {
            SmallLine(NO_ANSWER, Kit.colors.foreground)
            SmallLine(sending.text, maxLines = LATE_LINES)
        }
        is Sending.Ended -> ResultLine(sending.result)
    }
}

@Composable
private fun ResultLine(result: SendResult) {
    when (result) {
        SendResult.Sent, SendResult.Steered -> Unit
        is SendResult.Queued -> SmallLine(if (result.isHeld) HELD else "Waits until this turn ends")
        is SendResult.Refused -> SmallLine(result.why, Kit.colors.destructiveForeground)
        SendResult.Unsure -> SmallLine(UNSURE, Kit.colors.foreground)
    }
}

@Composable
private fun SmallLine(
    text: String,
    color: Color = Kit.colors.mutedForeground,
    maxLines: Int = Int.MAX_VALUE,
) {
    Words(
        text = text,
        modifier = Modifier
            .padding(horizontal = Space.RowInsetX)
            .semantics { liveRegion = LiveRegionMode.Polite },
        style = Type.Small,
        color = color,
        maxLines = maxLines,
    )
}

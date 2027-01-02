package os.a.harness.conversation

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import os.a.harness.ConnectionLine
import os.a.harness.NotLoaded
import os.a.harness.canLoad
import os.a.harness.model.Connection
import os.a.harness.model.Conversation
import os.a.harness.model.Phase
import os.a.harness.model.Sending
import os.a.harness.text.shownOf
import os.a.kit.controls.Words
import os.a.kit.list.EmptyState
import os.a.kit.list.Skeleton
import os.a.kit.list.TalkSkeleton
import os.a.kit.list.TopBar
import os.a.kit.markdown.Links
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Type
import os.a.kit.R as KitR

private const val GROUPS = 4
private val BetweenGroups = 44.dp

class Writing(
    val text: TextFieldState,
    val sending: Sending,
    val isReady: Boolean = true,
    val onSend: () -> Unit,
)

@Composable
fun ConversationScreen(
    conversation: Conversation,
    writing: Writing,
    onBack: () -> Unit,
    onEarlier: () -> Unit,
    threads: Set<Long>,
    onThread: (Long) -> Unit,
    modifier: Modifier = Modifier,
) {
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)
    val links = rememberLinks(threads, onThread)

    Column(
        modifier
            .fillMaxSize()
            .background(Kit.colors.background)
            .windowInsetsPadding(edges),
    ) {
        TopBar(
            title = conversation.title,
            onBack = onBack,
            below = { Below(conversation) },
        )

        key(conversation.id) {
            Talk(conversation, writing, onEarlier, links, Modifier.weight(1f))
        }

        Bottom(conversation, writing)
    }
}

@Composable
private fun Below(conversation: Conversation) {
    if (conversation.connection == Connection.Live) {
        Words(
            text = conversation.agent,
            style = Type.Small,
            color = Kit.colors.mutedForeground,
            maxLines = 1,
        )
    } else {
        ConnectionLine(conversation.connection)
    }
}

@Composable
private fun Talk(
    conversation: Conversation,
    writing: Writing,
    onEarlier: () -> Unit,
    links: Links,
    modifier: Modifier,
) {
    val shown = shownOf(conversation)
    val isLoading = conversation.standing.phase == Phase.Loading

    when {
        shown == null -> Opening(modifier)

        shown.isEmpty() && conversation.whyClosed != null -> EmptyState(
            icon = KitR.drawable.kit_message_square,
            title = "Not open",
            text = conversation.whyClosed,
            modifier = modifier.fillMaxWidth(),
        )

        shown.isEmpty() && isLoading && canLoad(conversation.connection) -> Opening(modifier)

        shown.isEmpty() && isLoading -> NotLoaded(
            text = "The messages appear when the Mac can be reached.",
            modifier = modifier.fillMaxWidth(),
        )

        shown.isEmpty() -> EmptyState(
            icon = KitR.drawable.kit_message_square,
            title = "No messages yet",
            text = "Write the first one below.",
            modifier = modifier.fillMaxWidth(),
        )

        else -> Entries(
            conversation = conversation,
            shown = shown,
            isSending = writing.sending == Sending.Now,
            onEarlier = onEarlier,
            links = links,
            modifier = modifier,
        )
    }
}

@Composable
private fun Opening(modifier: Modifier) {
    Skeleton(
        name = "Loading the conversation",
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState(), enabled = false)
            .padding(horizontal = Space.CardPad, vertical = FirstSpace),
    ) {
        repeat(GROUPS) {
            TalkSkeleton()
            Spacer(Modifier.height(BetweenGroups))
        }
    }
}

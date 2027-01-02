package os.a.harness.conversation

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import os.a.harness.model.Connection
import os.a.harness.model.Conversation
import os.a.harness.model.Standing
import os.a.harness.text.Shown
import os.a.kit.controls.ButtonLook
import os.a.kit.controls.RoundButton
import os.a.kit.controls.Spinner
import os.a.kit.controls.Words
import os.a.kit.markdown.Links
import os.a.kit.talk.follows
import os.a.kit.talk.rememberEndFollower
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Type
import os.a.kit.R as KitR

@Composable
internal fun Entries(
    conversation: Conversation,
    shown: List<Shown>,
    isSending: Boolean,
    onEarlier: () -> Unit,
    links: Links,
    modifier: Modifier,
) {
    val list = rememberLazyListState()
    val follower = rememberEndFollower(list)
    val place = remember(list) { Place(list) }
    val isPreparing = conversation.entries.firstOrNull()?.key != shown.first().entry.key
    val isLive = conversation.connection == Connection.Live
    val standing = conversation.standing.let { if (isLive) it else it.copy(activity = null) }
    val hasEarlier = isLive && (conversation.hasEarlier || isPreparing)
    var open by rememberSaveable { mutableStateOf(emptyList<Long>()) }

    fun toggle(key: Long) {
        follower.unfolding()
        open = if (key in open) open - key else open + key
    }

    DisposableEffect(shown, standing, hasEarlier) {
        place.keep(shown, hasEarlier)
        follower.changed(shown.size + extraRows(standing) + (if (hasEarlier) 1 else 0))
        onDispose { }
    }

    LaunchedEffect(isSending) {
        if (isSending) {
            follower.toEnd()
        }
    }

    NearTop(list, hasEarlier, shown.first().entry.key, onEarlier)

    Box(modifier.fillMaxWidth()) {
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .follows(follower),
            state = list,
            contentPadding = PaddingValues(
                start = Space.CardPad,
                top = FirstSpace,
                end = Space.CardPad,
                bottom = Space.CardPad,
            ),
        ) {
            if (hasEarlier) {
                earlier()
            }

            itemsIndexed(
                items = shown,
                key = { _, item -> item.entry.key },
                contentType = { _, item -> item.entry.row::class },
            ) { at, item ->
                val after = shown.getOrNull(at + 1)?.entry?.row

                Box(Modifier.padding(bottom = spaceBelow(item.entry.row, after))) {
                    EntryRow(
                        shown = item,
                        isInTurn = standing.isInTurn,
                        isOpen = item.entry.key in open,
                        onToggle = { toggle(item.entry.key) },
                        links = links,
                    )
                }
            }

            extras(standing, shown.last())
        }

        if (!follower.isFollowing && list.canScrollForward) {
            RoundButton(
                icon = KitR.drawable.kit_arrow_down,
                name = "To the end",
                onPress = follower::toEnd,
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = Space.ItemX),
                look = ButtonLook.Outline,
            )
        }
    }
}

private fun extraRows(standing: Standing): Int =
    listOfNotNull(standing.activity, standing.trouble).size

private fun LazyListScope.extras(standing: Standing, last: Shown) {
    val above = spaceAboveLine(last.entry.row)

    standing.activity?.let { activity ->
        item(key = "activity", contentType = "activity") {
            Row(
                modifier = Modifier
                    .padding(top = above)
                    .semantics { liveRegion = LiveRegionMode.Polite },
                horizontalArrangement = Arrangement.spacedBy(Space.ItemX),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Spinner()
                Words(activity, style = Type.Small, color = Kit.colors.mutedForeground)
            }
        }
    }

    standing.trouble?.let { trouble ->
        item(key = "trouble", contentType = "trouble") {
            Words(
                text = trouble,
                modifier = Modifier.padding(top = above),
                color = Kit.colors.destructiveForeground,
            )
        }
    }
}

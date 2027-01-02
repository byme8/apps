package os.a.harness.conversation

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filter
import os.a.harness.text.Shown
import os.a.kit.list.Skeleton
import os.a.kit.list.TalkSkeleton

private const val NEAR_TOP = 4
private const val EARLIER = "earlier"
private val BelowSkeleton = 44.dp

internal fun LazyListScope.earlier() {
    item(key = EARLIER, contentType = EARLIER) {
        Skeleton(
            name = "Loading earlier messages",
            modifier = Modifier.padding(bottom = BelowSkeleton),
            isLate = false,
        ) {
            TalkSkeleton()
        }
    }
}

internal class Place(private val list: LazyListState) {
    private var firstKey: Long? = null
    private var hadEarlier = false

    fun keep(shown: List<Shown>, hasEarlier: Boolean) {
        val first = shown.first().entry.key
        val isSame = first == firstKey && hasEarlier == hadEarlier
        val isStart = firstKey == null

        firstKey = first
        hadEarlier = hasEarlier

        if (isSame || isStart) {
            return
        }

        val visible = list.layoutInfo.visibleItemsInfo
        val anchor = visible.find { it.key is Long } ?: return
        val at = shown.indexOfFirst { it.entry.key == anchor.key }

        if (visible.first().key == EARLIER && at >= 0) {
            list.requestScrollToItem(at + (if (hasEarlier) 1 else 0), -anchor.offset)
        }
    }
}

@Composable
internal fun NearTop(
    list: LazyListState,
    hasEarlier: Boolean,
    firstKey: Long,
    onEarlier: () -> Unit,
) {
    val ask by rememberUpdatedState(onEarlier)

    if (hasEarlier) {
        LaunchedEffect(firstKey) {
            snapshotFlow { isNearTop(list) }
                .distinctUntilChanged()
                .filter { it }
                .collect { ask() }
        }
    }
}

private fun isNearTop(list: LazyListState): Boolean =
    list.layoutInfo.totalItemsCount > 0 && list.firstVisibleItemIndex < NEAR_TOP

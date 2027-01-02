package os.a.kit.talk

import androidx.compose.foundation.interaction.DragInteraction
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch

private const val PAST_ANY_ROW = 10_000_000

@Stable
class EndFollower internal constructor(
    private val list: LazyListState,
    private val scope: CoroutineScope,
    isAtEnd: Boolean,
) {
    var isFollowing by mutableStateOf(isAtEnd)
        private set

    private var rows = 0
    private var height = 0

    fun changed(count: Int) {
        rows = count
        stayAtEnd()
    }

    fun toEnd() {
        isFollowing = true
        stayAtEnd()
    }

    fun unfolding() {
        isFollowing = false
        scope.launch {
            repeat(2) { withFrameNanos { } }
            decide()
        }
    }

    internal fun resized(to: Int) {
        if (to != height) {
            height = to
            stayAtEnd()
        }
    }

    internal suspend fun watch() {
        scope.launch {
            list.interactionSource.interactions.collect { interaction ->
                if (interaction is DragInteraction.Start) {
                    isFollowing = false
                }
            }
        }

        snapshotFlow { list.isScrollInProgress }.drop(1).collect { isMoving ->
            if (!isMoving) {
                decide()
            }
        }
    }

    private fun decide() {
        isFollowing = !list.canScrollForward
    }

    private fun stayAtEnd() {
        if (isFollowing && rows > 0 && !list.isScrollInProgress) {
            list.requestScrollToItem(rows - 1, PAST_ANY_ROW)
        }
    }
}

fun Modifier.follows(follower: EndFollower): Modifier = layout { content, limits ->
    follower.resized(limits.maxHeight)

    val placed = content.measure(limits)

    layout(placed.width, placed.height) { placed.place(0, 0) }
}

@Composable
fun rememberEndFollower(list: LazyListState): EndFollower {
    val scope = rememberCoroutineScope()
    val saver = Saver<EndFollower, Boolean>(
        save = { it.isFollowing },
        restore = { EndFollower(list, scope, isAtEnd = it) },
    )
    val follower = rememberSaveable(list, saver = saver) { EndFollower(list, scope, isAtEnd = true) }

    LaunchedEffect(follower) { follower.watch() }

    return follower
}

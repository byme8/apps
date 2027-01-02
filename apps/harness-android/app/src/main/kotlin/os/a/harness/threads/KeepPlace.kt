package os.a.harness.threads

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import os.a.harness.model.Section
import os.a.harness.model.ThreadFact

typealias Places = Map<Any, Long>

fun keyOf(section: Section): Any = "section ${section.id}"

fun placesOf(sections: List<Section>, folded: List<String>): Places = buildMap {
    for (section in sections) {
        put(keyOf(section), 0)

        if (section.id !in folded) {
            section.threads.forEach { put(it.id, it.used) }
        }
    }
}

private class Held(var places: Places)

private fun LazyListState.hold(before: Places, after: Places) {
    val first = layoutInfo.visibleItemsInfo.firstOrNull() ?: return
    val keys = after.keys.toList()
    val isHeld = { key: Any -> key in after && before[key] == after[key] }

    if (firstVisibleItemIndex == 0 && firstVisibleItemScrollOffset == 0) {
        if (keys.firstOrNull() != first.key) {
            requestScrollToItem(0)
        }
    } else if (!isHeld(first.key)) {
        layoutInfo.visibleItemsInfo.find { isHeld(it.key) }?.let {
            requestScrollToItem(keys.indexOf(it.key), -it.offset)
        }
    }
}

@Composable
fun KeepPlace(state: LazyListState, sections: List<Section>, folded: List<String>) {
    val places = remember(sections, folded) { placesOf(sections, folded) }
    val held = remember(state) { Held(places) }

    SideEffect {
        if (held.places !== places) {
            state.hold(held.places, places)
            held.places = places
        }
    }
}

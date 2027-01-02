package os.a.harness.threads

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import os.a.harness.MacLine
import os.a.harness.NotLoaded
import os.a.harness.canLoad
import os.a.harness.model.Connection
import os.a.harness.model.Notice
import os.a.harness.model.Section
import os.a.harness.model.ThreadFact
import os.a.kit.controls.Chip
import os.a.kit.list.EmptyState
import os.a.kit.list.ListRow
import os.a.kit.list.ListRowSkeleton
import os.a.kit.list.Mark
import os.a.kit.list.SectionHeader
import os.a.kit.list.Skeleton
import os.a.kit.list.TopBar
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.R as KitR

private const val ROWS = 16

private fun needingMe(sections: List<Section>): List<Section> = sections.mapNotNull { section ->
    val threads = section.threads.filter(ThreadFact::needsMe).map { it.copy(level = 0) }

    if (threads.isEmpty()) null else section.copy(threads = threads)
}

@Composable
fun ThreadsScreen(
    mac: String,
    sections: List<Section>?,
    connection: Connection,
    notice: Notice?,
    isNeedsMe: Boolean,
    onNeedsMe: (Boolean) -> Unit,
    onOpen: (Long) -> Unit,
    modifier: Modifier = Modifier,
) {
    val now by minuteClock()
    var folded by rememberSaveable { mutableStateOf(emptyList<String>()) }

    fun toggle(id: String) {
        folded = if (id in folded) folded - id else folded + id
    }

    val needing = sections?.sumOf { section -> section.threads.count(ThreadFact::needsMe) }
    val shown = if (isNeedsMe) sections?.let(::needingMe) else sections
    val whole = rememberLazyListState()
    val needed = rememberLazyListState()
    val list = if (isNeedsMe) needed else whole
    val isStale = connection is Connection.Offline || connection is Connection.Refused
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)
    val bottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()

    shown?.let { KeepPlace(list, it, if (isNeedsMe) emptyList() else folded) }

    Column(
        modifier
            .fillMaxSize()
            .background(Kit.colors.background)
            .windowInsetsPadding(edges),
    ) {
        TopBar(
            title = "Threads",
            below = { MacLine(mac, connection) },
            trailing = { Chip("Needs me", needing, isNeedsMe, onNeedsMe) },
        )

        notice?.let {
            ListRow(
                title = it.text,
                detail = it.detail,
                mark = Mark.Failed,
                onPress = { onOpen(it.thread) },
            )
        }

        when {
            shown == null -> Loading(connection)
            shown.isEmpty() -> Nothing(isNeedsMe)
            else -> LazyColumn(
                modifier = Modifier.weight(1f),
                state = list,
                contentPadding = PaddingValues(top = Space.ItemX, bottom = bottom + Space.Gutter),
            ) {
                for (section in shown) {
                    section(
                        section = section,
                        isFolded = !isNeedsMe && section.id in folded,
                        now = now,
                        isStale = isStale,
                        onToggle = if (isNeedsMe) null else ({ toggle(section.id) }),
                        onOpen = onOpen,
                    )
                }
            }
        }
    }
}

private fun LazyListScope.section(
    section: Section,
    isFolded: Boolean,
    now: Long,
    isStale: Boolean,
    onToggle: (() -> Unit)?,
    onOpen: (Long) -> Unit,
) {
    item(key = keyOf(section), contentType = "section") {
        SectionHeader(
            name = section.name,
            count = section.threads.size,
            isFolded = isFolded,
            onToggle = onToggle,
            mark = section.mark,
            icon = if (section.isGroup) null else KitR.drawable.kit_folder,
        )
    }

    if (isFolded) {
        return
    }

    items(section.threads, key = ThreadFact::id, contentType = { "thread" }) { thread ->
        val age = ageOf(thread.used, now)

        ListRow(
            title = thread.title,
            detail = listOfNotNull(thread.agent, thread.folder, age, thread.unavailable).joinToString(" · "),
            mark = thread.mark,
            onPress = { onOpen(thread.id) },
            level = thread.level,
            isFaint = isStale || thread.unavailable != null,
            isStill = isStale,
        )
    }
}

@Composable
private fun Loading(connection: Connection) {
    if (!canLoad(connection)) {
        NotLoaded("The threads appear when the Mac can be reached.", Modifier.fillMaxSize())

        return
    }

    Skeleton(
        name = "Loading the threads",
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState(), enabled = false)
            .padding(top = Space.ItemX),
    ) {
        repeat(ROWS) { ListRowSkeleton(it) }
    }
}

@Composable
private fun Nothing(isNeedsMe: Boolean) {
    EmptyState(
        icon = if (isNeedsMe) KitR.drawable.kit_check else KitR.drawable.kit_message_square,
        title = if (isNeedsMe) "Nothing needs you" else "No threads yet",
        text = if (isNeedsMe) {
            "Permissions, questions and held messages appear here."
        } else {
            "Threads of the Mac appear here."
        },
        modifier = Modifier
            .fillMaxSize()
            .padding(bottom = Space.Gutter),
    )
}

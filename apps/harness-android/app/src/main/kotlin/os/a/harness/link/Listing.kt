package os.a.harness.link

import os.a.harness.model.Section
import os.a.harness.model.ThreadFact
import os.a.harness.remote.ThreadMark
import os.a.harness.remote.ThreadRow
import os.a.harness.remote.ThreadSection
import os.a.kit.list.Mark

private fun markOf(mark: ThreadMark): Mark = when (mark) {
    ThreadMark.NONE -> Mark.None
    ThreadMark.FINISHED -> Mark.Finished
    ThreadMark.WORKING -> Mark.Working
    ThreadMark.HELD -> Mark.Held
    ThreadMark.FAILED -> Mark.Failed
    ThreadMark.ASKING -> Mark.Asking
    ThreadMark.WAITING -> Mark.Waiting
}

private fun factOf(row: ThreadRow) = ThreadFact(
    id = row.number.toLong(),
    title = row.title,
    agent = row.agent,
    mark = markOf(row.mark),
    used = row.used.toLong(),
    folder = row.folder,
    unavailable = row.unavailable,
    level = row.level.toInt(),
)

fun sectionsOf(listed: List<ThreadSection>): List<Section> = listed.map { section ->
    Section(
        id = section.id,
        name = section.name,
        threads = section.threads.map(::factOf),
        isGroup = section.isGroup,
    )
}

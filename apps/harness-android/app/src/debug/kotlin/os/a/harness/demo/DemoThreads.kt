package os.a.harness.demo

import os.a.harness.model.Section
import os.a.harness.model.ThreadFact
import os.a.kit.list.Mark

private const val MINUTE = 60_000L
private const val HOUR = 60 * MINUTE
private const val DAY = 24 * HOUR

internal const val TALK = 1L
internal const val STREAM = 2L
internal const val REQUEST = 3L

internal fun demoSections(now: Long): List<Section> = listOf(
    Section(
        id = "apps",
        name = "apps",
        threads = listOf(
            ThreadFact(
                id = TALK,
                title = "Fix the diff scroll",
                agent = "Claude",
                mark = Mark.Finished,
                used = now - 2 * MINUTE,
            ),
            ThreadFact(
                id = STREAM,
                title = "Explain how the list follows the end of a reply while it grows",
                agent = "Codex",
                mark = Mark.Working,
                used = now,
                level = 1,
            ),
            ThreadFact(
                id = REQUEST,
                title = "Measure the start of the file manager",
                agent = "Claude",
                mark = Mark.Waiting,
                used = now - 5 * MINUTE,
                level = 1,
            ),
            ThreadFact(
                id = 4,
                title = "Which icon should the audio app get?",
                agent = "Claude",
                mark = Mark.Asking,
                used = now - 48 * MINUTE,
            ),
        ),
    ),
    Section(
        id = "notes",
        name = "notes",
        threads = listOf(
            ThreadFact(
                id = 5,
                title = "Sort the reading list",
                agent = "Codex",
                mark = Mark.Held,
                used = now - 3 * HOUR,
            ),
            ThreadFact(
                id = 6,
                title = "Import the old bookmarks",
                agent = "Claude",
                mark = Mark.Failed,
                used = now - 7 * HOUR,
            ),
            ThreadFact(
                id = 7,
                title = "Spelling of the travel notes",
                agent = "Claude",
                mark = Mark.None,
                used = now - 2 * DAY,
            ),
            ThreadFact(
                id = 8,
                title = "Recipes as plain text",
                agent = "Codex",
                mark = Mark.None,
                used = now - 12 * DAY,
                unavailable = "Folder is missing",
            ),
        ),
    ),
    Section(
        id = "site",
        name = "site",
        threads = listOf(
            ThreadFact(
                id = 9,
                title = "A darker footer",
                agent = "Claude",
                mark = Mark.None,
                used = now - 20 * DAY,
            ),
        ),
    ),
)

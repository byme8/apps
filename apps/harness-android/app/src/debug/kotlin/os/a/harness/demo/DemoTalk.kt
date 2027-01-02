package os.a.harness.demo

import os.a.harness.model.Asked
import os.a.harness.model.Asks
import os.a.harness.model.Connection
import os.a.harness.model.Conversation
import os.a.harness.model.Entry
import os.a.harness.model.Outcome
import os.a.harness.model.Phase
import os.a.harness.model.Progress
import os.a.harness.model.Receipt
import os.a.harness.model.Row
import os.a.harness.model.Standing
import os.a.harness.model.Step
import os.a.harness.model.ToolKind
import os.a.harness.model.Voice

private const val MINUTE = 60_000L

internal fun entriesOf(rows: List<Row>): List<Entry> =
    rows.mapIndexed { at, row -> Entry(at.toLong(), row) }

internal fun userText(text: String, at: Long, receipt: Receipt = Receipt.Delivered): Row =
    Row.Text(Voice.User, text, receipt = receipt, at = at)

private fun beginning(now: Long): List<Row> = listOf(
    userText("The list jumps while a reply streams. Find out why.", now - 31 * MINUTE),
    Row.Text(Voice.Thought, "Three places can scroll. I should read each of them first."),
    Row.Tool(ToolKind.Read, "Read", Outcome.Done, path = "conversation/Entries.kt"),
    Row.Tool(ToolKind.Search, "Search requestScrollToItem", Outcome.Done),
    Row.Text(Voice.Agent, Earlier),
)

internal fun finishedTalk(now: Long) = Conversation(
    id = TALK,
    title = "Fix the diff scroll",
    agent = "Claude",
    connection = Connection.Live,
    entries = entriesOf(
        beginning(now) + listOf(
            Row.Line("Earlier messages were summarised", "The list jumps in one of three places."),
            userText("Fix it, and keep my place when I read further up.", now - 9 * MINUTE),
            Row.Plan(
                listOf(
                    Step("Remove the second scroll", Progress.Completed),
                    Step("Turn following off on a drag", Progress.Completed),
                    Step("Look at it on the phone", Progress.InProgress),
                    Step("Clean up", Progress.Pending),
                ),
            ),
            Row.Tool(
                kind = ToolKind.Edit,
                title = "Edit",
                outcome = Outcome.Done,
                path = "conversation/Entries.kt",
                added = 14,
                removed = 31,
            ),
            Row.Tool(ToolKind.Execute, "bun tools/dev.ts build", Outcome.Failed),
            Row.Tool(ToolKind.Execute, "bun tools/dev.ts build", Outcome.Done),
            Row.Page("The list before and after"),
            Row.Unknown,
            Row.Text(Voice.Agent, Answer),
        ),
    ),
    standing = Standing(Phase.Ready),
)

internal fun askingTalk(now: Long) = Conversation(
    id = REQUEST,
    title = "Measure the start of the file manager",
    agent = "Claude",
    connection = Connection.Live,
    entries = entriesOf(
        listOf(
            Row.Text(
                voice = Voice.User,
                text = "How long does it take until the first window?",
                from = "Fix the diff scroll",
                receipt = Receipt.Delivered,
                at = now - 6 * MINUTE,
            ),
            Row.Text(Voice.Agent, "I measure ten starts of the release build."),
            Row.Tool(
                kind = ToolKind.Execute,
                title = "cargo build --release",
                outcome = Outcome.Running,
                asks = Asks.Permission,
            ),
        ),
    ),
    standing = Standing(
        phase = Phase.Working,
        isInTurn = true,
        requests = listOf(Asked(1, 1, "Run a command?", "cargo build --release -p files")),
    ),
)

internal fun growingTalk(now: Long, length: Int): Conversation {
    val isDone = length >= Growing.length

    return Conversation(
        id = STREAM,
        title = "Explain how the list follows the end of a reply while it grows",
        agent = "Codex",
        connection = Connection.Live,
        entries = entriesOf(
            beginning(now) + listOf(
                userText("Explain how it should work.", now),
                Row.Text(Voice.Agent, Growing.take(length)),
            ),
        ),
        standing = if (isDone) {
            Standing(Phase.Ready)
        } else {
            Standing(Phase.Working, isInTurn = true, activity = "Writing")
        },
    )
}

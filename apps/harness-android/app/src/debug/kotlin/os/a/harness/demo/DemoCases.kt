package os.a.harness.demo

import os.a.harness.model.Conversation
import os.a.harness.model.Outcome
import os.a.harness.model.Phase
import os.a.harness.model.Receipt
import os.a.harness.model.Row
import os.a.harness.model.SendResult
import os.a.harness.model.Sending
import os.a.harness.model.Standing
import os.a.harness.model.ToolKind
import os.a.harness.model.Voice

internal const val EARLIER = 11L
internal const val QUEUED = 12L
internal const val REFUSED = 13L
internal const val TROUBLE = 14L
internal const val OPENING = 15L
internal const val HELD = 16L
internal const val LATE = 17L
internal const val UNSURE = 18L

internal const val PAGE = 12
internal const val LONG = 60

private const val MINUTE = 60_000L
private const val ROUND = 4
private const val UNSENT = "Then measure it again on the phone."

private fun roundOf(at: Int, now: Long): Row {
    val number = at / ROUND + 1

    return when (at % ROUND) {
        0 -> userText("Question $number: what does step $number do?", now - (LONG - at) * MINUTE)
        1 -> Row.Tool(ToolKind.Read, "Read", Outcome.Done, path = "steps/Step$number.kt")
        2 -> Row.Tool(ToolKind.Search, "Search step$number", Outcome.Done)
        else -> Row.Text(
            voice = Voice.Agent,
            text = "**Answer $number.** Step $number reads what step ${number - 1} wrote, checks " +
                "each line of it and gives the lines that are right to the next step.",
        )
    }
}

internal fun longTalk(now: Long, length: Int): Conversation = finishedTalk(now).copy(
    id = EARLIER,
    title = "Go through the steps of the import",
    entries = entriesOf(List(LONG) { roundOf(it, now) }).takeLast(length),
    hasEarlier = length < LONG,
)

internal fun openingTalk(now: Long): Conversation = finishedTalk(now).copy(
    id = OPENING,
    entries = emptyList(),
    standing = Standing(Phase.Loading),
)

internal fun queuedTalk(now: Long): Conversation {
    val talk = askingTalk(now)
    val waiting = userText(UNSENT, now, Receipt.Waiting)

    return talk.copy(
        id = QUEUED,
        entries = entriesOf(
            listOf(
                talk.entries.first().row,
                Row.Text(Voice.Agent, "I measure ten starts of the release build."),
                Row.Tool(ToolKind.Execute, "cargo build --release", Outcome.Running),
                waiting,
            ),
        ),
        standing = Standing(Phase.Working, isInTurn = true, activity = "Running a command"),
    )
}

internal fun troubledTalk(now: Long): Conversation = finishedTalk(now).copy(
    id = TROUBLE,
    standing = Standing(
        phase = Phase.Stopped,
        trouble = "The agent ended: it is not signed in. Sign in on the Mac, then send again.",
    ),
)

internal fun unsentOf(thread: Long): String = if (thread == REFUSED || thread == UNSURE) UNSENT else ""

internal fun resultOf(thread: Long): SendResult = when (thread) {
    QUEUED -> SendResult.Queued(isHeld = false)
    HELD -> SendResult.Queued(isHeld = true)
    UNSURE -> SendResult.Unsure
    REFUSED -> SendResult.Refused("The folder of this thread is missing. Nothing was sent.")
    else -> SendResult.Sent
}

internal fun firstSendingOf(thread: Long): Sending {
    val result = resultOf(thread)

    return when {
        thread == LATE -> Sending.Late(UNSENT)
        result == SendResult.Sent -> Sending.Idle
        else -> Sending.Ended(result)
    }
}

internal fun sentText(text: String, result: SendResult): Row {
    val receipt = if (result is SendResult.Queued) Receipt.Waiting else Receipt.Delivered

    return userText(text, System.currentTimeMillis(), receipt)
}

package os.a.harness.link

import os.a.harness.model.Asked
import os.a.harness.model.Asks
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
import os.a.harness.remote.TalkAsks
import os.a.harness.remote.TalkEntry
import os.a.harness.remote.TalkOutcome
import os.a.harness.remote.TalkPhase
import os.a.harness.remote.TalkProgress
import os.a.harness.remote.TalkReceipt
import os.a.harness.remote.TalkRow
import os.a.harness.remote.TalkStanding
import os.a.harness.remote.TalkTool
import os.a.harness.remote.TalkVoice

private fun voiceOf(voice: TalkVoice): Voice = when (voice) {
    TalkVoice.USER -> Voice.User
    TalkVoice.AGENT -> Voice.Agent
    TalkVoice.THOUGHT -> Voice.Thought
    TalkVoice.NOTE -> Voice.Note
    TalkVoice.FORK -> Voice.Fork
}

private fun receiptOf(receipt: TalkReceipt): Receipt = when (receipt) {
    TalkReceipt.WAITING -> Receipt.Waiting
    TalkReceipt.DELIVERED -> Receipt.Delivered
}

private fun toolOf(tool: TalkTool): ToolKind = when (tool) {
    TalkTool.READ -> ToolKind.Read
    TalkTool.EDIT -> ToolKind.Edit
    TalkTool.DELETE -> ToolKind.Delete
    TalkTool.MOVE -> ToolKind.Move
    TalkTool.SEARCH -> ToolKind.Search
    TalkTool.EXECUTE -> ToolKind.Execute
    TalkTool.THINK -> ToolKind.Think
    TalkTool.FETCH -> ToolKind.Fetch
    TalkTool.SWITCH_MODE -> ToolKind.SwitchMode
    TalkTool.QUESTION -> ToolKind.Question
    TalkTool.LOOK_UP -> ToolKind.LookUp
    TalkTool.THREAD -> ToolKind.Thread
    TalkTool.OTHER -> ToolKind.Other
}

private fun outcomeOf(outcome: TalkOutcome): Outcome = when (outcome) {
    TalkOutcome.RUNNING -> Outcome.Running
    TalkOutcome.DONE -> Outcome.Done
    TalkOutcome.FAILED -> Outcome.Failed
    TalkOutcome.DECLINED -> Outcome.Declined
    TalkOutcome.REJECTED -> Outcome.Rejected
    TalkOutcome.WITHDRAWN -> Outcome.Withdrawn
    TalkOutcome.CANCELLED -> Outcome.Cancelled
    TalkOutcome.UNKNOWN -> Outcome.Unknown
}

private fun asksOf(asks: TalkAsks): Asks = when (asks) {
    TalkAsks.PERMISSION -> Asks.Permission
    TalkAsks.QUESTION -> Asks.Question
}

private fun progressOf(progress: TalkProgress): Progress = when (progress) {
    TalkProgress.PENDING -> Progress.Pending
    TalkProgress.IN_PROGRESS -> Progress.InProgress
    TalkProgress.COMPLETED -> Progress.Completed
}

private fun phaseOf(phase: TalkPhase): Phase = when (phase) {
    TalkPhase.LOADING -> Phase.Loading
    TalkPhase.READY -> Phase.Ready
    TalkPhase.WORKING -> Phase.Working
    TalkPhase.STOPPED -> Phase.Stopped
}

private fun rowOf(row: TalkRow): Row = when (row) {
    is TalkRow.Said -> Row.Text(
        voice = voiceOf(row.voice),
        text = row.text,
        from = row.from,
        receipt = row.receipt?.let(::receiptOf),
        at = row.at?.toLong(),
    )
    is TalkRow.Line -> Row.Line(row.line, row.text)
    is TalkRow.Tool -> Row.Tool(
        kind = toolOf(row.tool),
        title = row.title,
        outcome = outcomeOf(row.outcome),
        path = row.path,
        added = row.added.toInt(),
        removed = row.removed.toInt(),
        asks = row.asks?.let(::asksOf),
    )
    is TalkRow.Plan -> Row.Plan(row.steps.map { Step(it.text, progressOf(it.progress)) })
    is TalkRow.Page -> Row.Page(row.title)
    TalkRow.Unknown -> Row.Unknown
}

private fun entryOf(entry: TalkEntry) = Entry(entry.key.toLong(), rowOf(entry.row))

fun standingOf(standing: TalkStanding) = Standing(
    phase = phaseOf(standing.phase),
    isInTurn = standing.inTurn,
    status = standing.status,
    activity = standing.activity,
    trouble = standing.trouble,
    requests = standing.requests.map { asked ->
        Asked(asked.opening.toLong(), asked.number.toLong(), asked.title, asked.text)
    },
)

fun merged(held: List<Entry>, entries: List<TalkEntry>, gone: List<ULong>): List<Entry> {
    val next = entries.map(::entryOf)
    val last = held.lastOrNull()
    val only = next.singleOrNull()

    return when {
        held.isEmpty() -> next
        next.isEmpty() && gone.isEmpty() -> held
        gone.isEmpty() && only != null && only.key == last?.key -> held.dropLast(1) + only
        else -> {
            val left = gone.mapTo(HashSet(), ULong::toLong)
            val fresh = next.associateBy(Entry::key)
            val kept = held.filter { it.key !in left && it.key !in fresh }

            (kept + next).sortedBy(Entry::key)
        }
    }
}

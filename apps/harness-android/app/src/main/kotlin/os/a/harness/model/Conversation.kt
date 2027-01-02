package os.a.harness.model

enum class Voice { User, Agent, Thought, Note, Fork }

enum class Receipt { Waiting, Delivered }

enum class ToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    SwitchMode,
    Question,
    LookUp,
    Thread,
    Other,
}

enum class Outcome { Running, Done, Failed, Declined, Rejected, Withdrawn, Cancelled, Unknown }

enum class Asks { Permission, Question }

enum class Progress { Pending, InProgress, Completed }

enum class Phase { Loading, Ready, Working, Stopped }

data class Step(val text: String, val progress: Progress)

sealed interface Row {
    data class Text(
        val voice: Voice,
        val text: String,
        val from: String? = null,
        val receipt: Receipt? = null,
        val at: Long? = null,
    ) : Row

    data class Line(val line: String, val text: String? = null) : Row

    data class Tool(
        val kind: ToolKind,
        val title: String,
        val outcome: Outcome,
        val path: String? = null,
        val added: Int = 0,
        val removed: Int = 0,
        val asks: Asks? = null,
    ) : Row

    data class Plan(val steps: List<Step>) : Row

    data class Page(val title: String) : Row

    data object Unknown : Row
}

data class Entry(val key: Long, val row: Row)

data class Asked(val opening: Long, val number: Long, val title: String, val text: String)

data class Standing(
    val phase: Phase,
    val isInTurn: Boolean = false,
    val status: String? = null,
    val activity: String? = null,
    val trouble: String? = null,
    val requests: List<Asked> = emptyList(),
)

data class Talk(
    val title: String? = null,
    val agent: String? = null,
    val entries: List<Entry> = emptyList(),
    val standing: Standing = Standing(Phase.Loading),
    val hasEarlier: Boolean = false,
    val whyClosed: String? = null,
)

data class Conversation(
    val id: Long,
    val title: String,
    val agent: String,
    val connection: Connection,
    val entries: List<Entry>,
    val standing: Standing,
    val hasEarlier: Boolean = false,
    val whyClosed: String? = null,
)

sealed interface SendResult {
    data object Sent : SendResult

    data object Steered : SendResult

    data class Queued(val isHeld: Boolean) : SendResult

    data class Refused(val why: String) : SendResult

    data object Unsure : SendResult
}

sealed interface Sending {
    data object Idle : Sending

    data object Now : Sending

    class Late(val text: String) : Sending

    data class Ended(val result: SendResult) : Sending
}

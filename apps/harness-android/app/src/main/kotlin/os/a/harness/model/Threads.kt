package os.a.harness.model

import os.a.kit.list.Mark

data class ThreadFact(
    val id: Long,
    val title: String,
    val agent: String,
    val mark: Mark,
    val used: Long,
    val folder: String? = null,
    val unavailable: String? = null,
    val level: Int = 0,
) {
    val needsMe: Boolean
        get() = mark == Mark.Waiting || mark == Mark.Asking || mark == Mark.Held
}

data class Section(
    val id: String,
    val name: String,
    val threads: List<ThreadFact>,
    val isGroup: Boolean = false,
) {
    val mark: Mark
        get() = threads.maxOfOrNull(ThreadFact::mark) ?: Mark.None
}

data class Notice(val thread: Long, val text: String, val title: String, val others: Int = 0) {
    val detail get() = if (others == 0) title else "$title · and $others more"
}

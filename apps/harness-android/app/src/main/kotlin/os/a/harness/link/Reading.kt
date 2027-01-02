package os.a.harness.link

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import os.a.harness.model.Phase
import os.a.harness.model.Section
import os.a.harness.model.Standing
import os.a.harness.model.Talk
import os.a.harness.model.ThreadFact
import os.a.harness.remote.OpenThread
import os.a.harness.remote.RemoteEvent
import os.a.harness.remote.TalkNews

private class Held(val number: Long) {
    val thread = OpenThread(number.toULong())

    var talk by mutableStateOf(Talk())
    var isMissing = false
}

private fun factOf(number: Long, sections: List<Section>?): ThreadFact? =
    sections?.firstNotNullOfOrNull { section -> section.threads.find { it.id == number } }

class Reading(private val line: Line) {
    private var held by mutableStateOf(emptyList<Held>())
    private var isInFront = false

    var sections: List<Section>? = null
        private set

    fun talkOf(number: Long): Talk? = held.find { it.number == number }?.talk

    fun show(numbers: List<Long>) {
        val before = held
        val wasOpen = before.lastOrNull()

        held = numbers.map { number ->
            before.find { it.number == number } ?: Held(number).also(::learn)
        }

        val open = held.lastOrNull()

        if (open !== wasOpen) {
            if (open == null) line.leave() else tell(open)
        }

        (before - held.toSet()).forEach { it.thread.close() }
    }

    fun live() {
        held.lastOrNull()?.let(::tell)
    }

    fun look(isLooking: Boolean) {
        isInFront = isLooking

        if (held.isNotEmpty()) {
            line.looking(isLooking)
        }
    }

    fun older() {
        line.older()
    }

    fun hear(event: RemoteEvent) {
        when (event) {
            is RemoteEvent.Threads -> listed(sectionsOf(event.sections))
            is RemoteEvent.Talk -> changed(event.news)
            is RemoteEvent.NotOpen -> notOpen(event.thread, event.why)
            else -> Unit
        }
    }

    private fun listed(listed: List<Section>) {
        sections = listed
        held.forEach(::learn)

        held.lastOrNull()?.let { open ->
            if (open.isMissing && factOf(open.number, listed) != null) {
                open.isMissing = false
                tell(open)
            }
        }
    }

    private fun changed(news: TalkNews) {
        val open = openAs(news.thread) ?: return
        val talk = open.talk
        val before = if (news.isWhole) emptyList() else talk.entries

        open.talk = talk.copy(
            entries = merged(before, news.entries, news.gone),
            standing = news.standing?.let(::standingOf) ?: talk.standing,
            hasEarlier = news.hasEarlier,
            whyClosed = null,
        )
    }

    private fun notOpen(number: ULong, why: String) {
        val open = openAs(number) ?: return

        open.isMissing = factOf(open.number, sections) == null
        open.talk = open.talk.copy(
            standing = Standing(Phase.Ready),
            hasEarlier = false,
            whyClosed = why,
        )
    }

    fun forget() {
        sections = null
        show(emptyList())
    }

    private fun openAs(number: ULong): Held? =
        held.lastOrNull()?.takeIf { it.number == number.toLong() }

    private fun tell(open: Held) {
        line.read(open.thread)
        line.looking(isInFront)
    }

    private fun learn(one: Held) {
        val fact = factOf(one.number, sections)

        if (fact != null) {
            one.talk = one.talk.copy(title = fact.title, agent = fact.agent)
        } else if (one.talk.whyClosed != null && sections != null) {
            one.isMissing = true
        }
    }
}

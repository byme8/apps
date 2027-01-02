package os.a.harness.threads

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import kotlinx.coroutines.delay
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes

private val Tick = 1.minutes

fun ageOf(used: Long, now: Long): String? {
    if (used == 0L) {
        return null
    }

    val age = (now - used).milliseconds

    return when {
        age.inWholeMinutes < 1 -> "now"
        age.inWholeHours < 1 -> "${age.inWholeMinutes}m"
        age.inWholeDays < 1 -> "${age.inWholeHours}h"
        else -> "${age.inWholeDays}d"
    }
}

@Composable
fun minuteClock(): State<Long> = produceState(System.currentTimeMillis()) {
    while (true) {
        value = System.currentTimeMillis()
        delay(Tick)
    }
}

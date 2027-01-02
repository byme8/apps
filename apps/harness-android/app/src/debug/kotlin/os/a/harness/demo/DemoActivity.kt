package os.a.harness.demo

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import os.a.harness.model.Connection
import os.a.harness.model.Pairing
import os.a.harness.pairing.PairingScreen
import os.a.harness.threads.ThreadsScreen
import os.a.kit.theme.KitTheme

private const val SCREEN = "screen"
private const val LINK = "harness://pair?key=3b6a27bcceb6a42d&at=192.168.1.20:7410"

class DemoActivity : ComponentActivity() {
    private var screen by mutableStateOf("threads")
    private var start by mutableIntStateOf(0)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        show(intent)
        setContent { KitTheme { key(start) { Demo(screen) } } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        show(intent)
    }

    private fun show(intent: Intent) {
        screen = intent.getStringExtra(SCREEN) ?: "threads"
        start++
    }
}

@Composable
private fun Demo(screen: String) {
    when (screen) {
        "pairing" -> DemoPairing(Pairing.Ready)
        "waiting" -> DemoPairing(Pairing.Waiting("402816"))
        "failed" ->
            DemoPairing(Pairing.Failed("This pairing link does not work. Make a new one."))
        "threads" -> DemoList()
        "needsMe" -> DemoList(isNeedsMe = true)
        "empty" -> DemoList(isEmpty = true)
        "offline" -> DemoList(connection = Connection.Offline())
        "conversation" -> DemoList(opened = TALK)
        "loading" -> DemoList(isLoaded = false)
        "unloaded" -> DemoList(isLoaded = false, connection = Connection.Offline())
        "opening" -> DemoList(opened = OPENING)
        "earlier" -> DemoList(opened = EARLIER)
        "queued" -> DemoList(opened = QUEUED)
        "refused" -> DemoList(opened = REFUSED)
        "held" -> DemoList(opened = HELD)
        "late" -> DemoList(opened = LATE)
        "unsure" -> DemoList(opened = UNSURE)
        "trouble" -> DemoList(opened = TROUBLE)
        "request" -> DemoList(opened = REQUEST)
        "stream" -> DemoList(opened = STREAM)
        else -> error("no demo screen is called $screen")
    }
}

@Composable
private fun DemoPairing(first: Pairing) {
    var pairing by remember { mutableStateOf(first) }
    val link = remember { TextFieldState(if (first is Pairing.Failed) LINK else "") }

    PairingScreen(
        pairing = pairing,
        link = link,
        onPair = { pairing = Pairing.Waiting("402816") },
        onCancel = { pairing = Pairing.Ready },
    )
}

@Composable
private fun DemoList(
    isNeedsMe: Boolean = false,
    isEmpty: Boolean = false,
    isLoaded: Boolean = true,
    opened: Long? = null,
    connection: Connection = Connection.Live,
) {
    val now = remember { System.currentTimeMillis() }
    val sections = remember { if (isEmpty) emptyList() else demoSections(now) }
    var isOnlyNeedsMe by remember { mutableStateOf(isNeedsMe) }
    var open by remember { mutableStateOf(opened) }
    val shown = open

    BackHandler(enabled = shown != null) { open = null }

    if (shown == null) {
        ThreadsScreen(
            mac = "MacBook Pro",
            sections = sections.takeIf { isLoaded },
            connection = connection,
            notice = null,
            isNeedsMe = isOnlyNeedsMe,
            onNeedsMe = { isOnlyNeedsMe = it },
            onOpen = { open = it },
        )
    } else {
        key(shown) {
            DemoConversation(
                thread = shown,
                now = now,
                connection = connection,
                message = rememberTextFieldState(unsentOf(shown)),
                onBack = { open = null },
                threads = sections.flatMapTo(HashSet()) { it.threads.map { thread -> thread.id } },
                onThread = { open = it },
            )
        }
    }
}

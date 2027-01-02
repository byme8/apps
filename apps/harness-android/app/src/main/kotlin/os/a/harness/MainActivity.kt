package os.a.harness

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import os.a.harness.link.Phone
import os.a.harness.model.Pairing
import os.a.harness.model.Shown
import os.a.harness.pairing.PairingScreen
import os.a.harness.pairing.linkFrom
import os.a.kit.theme.Kit
import os.a.kit.theme.KitTheme

class MainActivity : ComponentActivity() {
    private val phone get() = (application as HarnessApp).phone

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val isFromHistory = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0

        if (savedInstanceState == null && !isFromHistory) {
            linkFrom(intent)?.let(phone::offer)
        }

        setContent { KitTheme { Start(phone) } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        linkFrom(intent)?.let(phone::offer)
    }

    override fun onStart() {
        super.onStart()
        phone.comeToFront()
    }

    override fun onStop() {
        phone.leaveFront()
        super.onStop()
    }
}

@Composable
private fun Start(phone: Phone) {
    when (val shown = phone.shown) {
        Shown.Opening -> Box(Modifier.fillMaxSize().background(Kit.colors.background))
        Shown.KeyRefused -> KeyRefusedScreen()
        is Shown.Paired -> PairedScreen(shown, phone.reading, phone.sender)
        is Shown.Unpaired -> {
            val pairing = shown.pairing
            val isTrying = pairing == Pairing.Connecting || pairing is Pairing.Waiting

            BackHandler(enabled = isTrying, onBack = phone::cancel)
            PairingScreen(pairing, phone.field, phone::pair, phone::cancel)
        }
    }
}

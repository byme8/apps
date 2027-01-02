package os.a.harness.pairing

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.keepScreenOn
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import os.a.harness.model.Pairing
import os.a.kit.controls.Button
import os.a.kit.controls.ButtonLook
import os.a.kit.controls.TextField
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Type

private const val GROUP = 3
private val WidestColumn = 480.dp

@Composable
fun PairingScreen(
    pairing: Pairing,
    link: TextFieldState,
    onPair: () -> Unit,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(Kit.colors.background)
            .safeDrawingPadding(),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            modifier = Modifier
                .widthIn(max = WidestColumn)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(Space.Gutter),
            verticalArrangement = Arrangement.spacedBy(Space.Gutter),
        ) {
            if (pairing is Pairing.Waiting) {
                Waiting(pairing.digits, onCancel)
            } else {
                Linking(pairing, link, onPair, onCancel)
            }
        }
    }
}

@Composable
private fun Title(title: String, text: String) {
    Column(verticalArrangement = Arrangement.spacedBy(Space.ItemX)) {
        Words(
            text = title,
            modifier = Modifier.semantics { heading() },
            style = Type.Heading,
            color = Kit.colors.foregroundStrong,
        )
        Words(text, style = Type.Reading, color = Kit.colors.mutedForeground)
    }
}

@Composable
private fun Linking(
    pairing: Pairing,
    link: TextFieldState,
    onPair: () -> Unit,
    onCancel: () -> Unit,
) {
    val isConnecting = pairing == Pairing.Connecting
    val isReady = !isConnecting && link.text.isNotBlank()

    Title(
        title = "Pair with your Mac",
        text = "In Harness on the Mac, open Settings, then Devices, and make a pairing link.",
    )

    TextField(
        state = link,
        label = "Pairing link",
        hint = "harness://pair?…",
        problem = (pairing as? Pairing.Failed)?.why,
        isEnabled = !isConnecting,
        keyboard = KeyboardOptions(
            autoCorrectEnabled = false,
            keyboardType = KeyboardType.Uri,
            imeAction = ImeAction.Go,
        ),
        onDone = { if (isReady) onPair() },
    )

    Button(
        text = if (isConnecting) "Connecting" else "Pair",
        onPress = onPair,
        modifier = Modifier.fillMaxWidth(),
        isEnabled = isReady,
        isBusy = isConnecting,
    )

    if (isConnecting) {
        Button("Cancel", onCancel, Modifier.fillMaxWidth(), ButtonLook.Outline)
    }
}

@Composable
private fun Waiting(digits: String, onCancel: () -> Unit) {
    Title(
        title = "Waiting for the Mac",
        text = "The Mac now asks: Let this device in?",
    )

    Words(
        text = digits.chunked(GROUP).joinToString(" "),
        modifier = Modifier
            .fillMaxWidth()
            .keepScreenOn()
            .semantics {
                contentDescription = digits.toList().joinToString(" ")
                liveRegion = LiveRegionMode.Polite
            },
        style = Type.Digits,
        color = Kit.colors.foregroundStrong,
        maxLines = 1,
    )

    Words(
        text = "Let it in only if the Mac shows the same six digits.",
        style = Type.Reading,
    )

    Button("Cancel", onCancel, Modifier.fillMaxWidth(), ButtonLook.Outline)
}

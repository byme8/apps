package os.a.kit.talk

import android.view.KeyEvent.FLAG_SOFT_KEYBOARD
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreInterceptKeyBeforeSoftKeyboard
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import os.a.kit.R
import os.a.kit.controls.Hint
import os.a.kit.controls.RoundButton
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type
import kotlin.math.roundToInt

private const val MOST_LINES = 6
private const val FEWEST_LINES = 3
private val Unchanged = InputTransformation { revertAllChanges() }
private val BoxShape = RoundedCornerShape(Radius.Composer)

private fun isSendingKey(event: KeyEvent): Boolean {
    val isOnScreen = event.nativeKeyEvent.flags and FLAG_SOFT_KEYBOARD != 0

    return event.key == Key.Enter && !event.isShiftPressed && !isOnScreen
}

@Composable
private fun linesInView(): Int =
    (MOST_LINES / LocalDensity.current.fontScale).roundToInt().coerceIn(FEWEST_LINES, MOST_LINES)

@Composable
fun MessageBox(
    state: TextFieldState,
    hint: String,
    onSend: () -> Unit,
    modifier: Modifier = Modifier,
    canSend: Boolean = true,
    isSending: Boolean = false,
) {
    val colors = Kit.colors
    val isReady = canSend && !isSending && state.text.isNotBlank()

    Row(
        modifier = modifier
            .fillMaxWidth()
            .background(colors.popover, BoxShape)
            .border(Stroke.Hairline, colors.input, BoxShape),
        verticalAlignment = Alignment.Bottom,
    ) {
        BasicTextField(
            state = state,
            modifier = Modifier
                .weight(1f)
                .onPreInterceptKeyBeforeSoftKeyboard { event ->
                    val isSend = isSendingKey(event)

                    if (isSend && isReady && event.type == KeyEventType.KeyDown) {
                        onSend()
                    }

                    isSend
                }
                .semantics { contentDescription = hint },
            inputTransformation = if (isSending) Unchanged else null,
            textStyle = Type.Reading.copy(
                color = if (isSending) colors.mutedForeground else colors.foreground,
            ),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
            lineLimits = TextFieldLineLimits.MultiLine(maxHeightInLines = linesInView()),
            cursorBrush = SolidColor(colors.foreground),
            decorator = { field ->
                Box(Modifier.padding(start = Space.Edge, top = 12.dp, bottom = 12.dp)) {
                    Hint(hint, state)
                    field()
                }
            },
        )
        RoundButton(
            icon = R.drawable.kit_arrow_up,
            name = if (isSending) "Sending" else "Send",
            onPress = onSend,
            isEnabled = isReady,
            isBusy = isSending,
        )
    }
}

package os.a.kit.controls

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.KeyboardActionHandler
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

private val FieldShape = RoundedCornerShape(Radius.Field)
private const val MOST_LINES = 4

@Composable
internal fun Hint(text: String, state: TextFieldState) {
    if (state.text.isEmpty()) {
        Words(text, style = Type.Reading, color = Kit.colors.mutedForeground, maxLines = 1)
    }
}

@Composable
fun TextField(
    state: TextFieldState,
    label: String,
    modifier: Modifier = Modifier,
    hint: String = "",
    problem: String? = null,
    isEnabled: Boolean = true,
    keyboard: KeyboardOptions = KeyboardOptions.Default,
    onDone: KeyboardActionHandler? = null,
) {
    val colors = Kit.colors
    var isFocused by remember { mutableStateOf(false) }

    val edge = when {
        problem != null -> colors.destructive
        isFocused -> colors.ring
        else -> colors.input
    }

    Column(modifier, verticalArrangement = Arrangement.spacedBy(Space.ItemY)) {
        Words(label, style = Type.ControlStrong)
        BasicTextField(
            state = state,
            modifier = Modifier
                .fillMaxWidth()
                .onFocusChanged { isFocused = it.isFocused }
                .semantics {
                    contentDescription = label
                    problem?.let { error(it) }
                },
            enabled = isEnabled,
            textStyle = Type.Reading.copy(color = colors.foreground),
            keyboardOptions = keyboard,
            onKeyboardAction = onDone,
            lineLimits = TextFieldLineLimits.MultiLine(maxHeightInLines = MOST_LINES),
            cursorBrush = SolidColor(colors.foreground),
            decorator = { field ->
                Box(
                    modifier = Modifier
                        .heightIn(min = TouchSize)
                        .background(colors.popover, FieldShape)
                        .border(if (isFocused) Stroke.Bold else Stroke.Hairline, edge, FieldShape)
                        .padding(horizontal = Space.InsetPad, vertical = Space.ButtonPadX),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    Hint(hint, state)
                    field()
                }
            },
        )

        if (problem != null) {
            Words(
                text = problem,
                modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                color = colors.destructiveForeground,
            )
        }
    }
}

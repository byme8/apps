package os.a.kit.controls

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import os.a.kit.theme.Kit
import os.a.kit.theme.Type
import kotlin.math.roundToInt

@Composable
private fun inLargeText(lines: Int): Int =
    if (lines == Int.MAX_VALUE) lines else (lines * LocalDensity.current.fontScale).roundToInt()

@Composable
fun Words(
    text: String,
    modifier: Modifier = Modifier,
    style: TextStyle = Type.Control,
    color: Color = Kit.colors.foreground,
    maxLines: Int = Int.MAX_VALUE,
) {
    BasicText(
        text = text,
        modifier = modifier,
        style = style.copy(color = color),
        overflow = TextOverflow.Ellipsis,
        maxLines = inLargeText(maxLines).coerceAtLeast(maxLines),
    )
}

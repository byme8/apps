package os.a.kit.list

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import os.a.kit.R
import os.a.kit.controls.Glyph
import os.a.kit.controls.Turning
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Palette
import os.a.kit.theme.Type

private const val WORKING_TURN_MS = 3_000
private val SignSize = 14.dp

enum class Mark(val word: String?) {
    None(null),
    Finished("Finished"),
    Working("Working"),
    Held("Message"),
    Failed("Failed"),
    Asking("Question"),
    Waiting("Permission"),
}

private fun colorOf(mark: Mark, colors: Palette): Color = when (mark) {
    Mark.None -> colors.mutedForeground
    Mark.Finished -> colors.success
    Mark.Working -> colors.accentBrand
    Mark.Held, Mark.Waiting -> colors.warning
    Mark.Failed -> colors.destructiveForeground
    Mark.Asking -> colors.asking
}

@Composable
private fun Solid(@DrawableRes shape: Int, @DrawableRes sign: Int?, color: Color) {
    Box {
        Glyph(shape, color = color, size = SignSize)

        if (sign != null) {
            Glyph(sign, color = Kit.colors.card, size = SignSize)
        }
    }
}

@Composable
fun MarkSign(
    mark: Mark,
    modifier: Modifier = Modifier,
    hasWord: Boolean = true,
    isStill: Boolean = false,
) {
    val word = mark.word ?: return
    val color = colorOf(mark, Kit.colors)

    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        when (mark) {
            Mark.None -> Unit
            Mark.Finished -> Solid(R.drawable.kit_solid_circle, R.drawable.kit_sign_check, color)
            Mark.Working -> if (isStill) {
                Glyph(R.drawable.kit_circle_dashed, color = color, size = SignSize)
            } else {
                Turning(R.drawable.kit_circle_dashed, color, SignSize, WORKING_TURN_MS)
            }
            Mark.Held -> Solid(R.drawable.kit_solid_message, null, color)
            Mark.Failed -> Solid(R.drawable.kit_solid_circle, R.drawable.kit_sign_alert, color)
            Mark.Asking -> Solid(R.drawable.kit_solid_circle, R.drawable.kit_sign_question, color)
            Mark.Waiting -> Solid(R.drawable.kit_solid_shield, R.drawable.kit_sign_alert, color)
        }

        if (hasWord) {
            Words(word, style = Type.SmallStrong, color = color, maxLines = 1)
        }
    }
}

package os.a.kit.talk

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import os.a.kit.controls.Glyph
import os.a.kit.controls.Spinner
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Type

private val LineHeight = 28.dp

enum class Tone { Quiet, Bad, Permission, Question }

@Composable
fun ToolLine(
    @DrawableRes icon: Int,
    text: String,
    modifier: Modifier = Modifier,
    added: Int = 0,
    removed: Int = 0,
    word: String? = null,
    tone: Tone = Tone.Quiet,
    isBusy: Boolean = false,
) {
    val colors = Kit.colors

    val color = when (tone) {
        Tone.Quiet -> colors.mutedForeground
        Tone.Bad -> colors.destructiveForeground
        Tone.Permission -> colors.warning
        Tone.Question -> colors.asking
    }

    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = LineHeight)
            .semantics(mergeDescendants = true) {
                if (isBusy) {
                    stateDescription = "Running"
                }
            },
        horizontalArrangement = Arrangement.spacedBy(Space.ItemX),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Glyph(icon, color = if (tone == Tone.Bad) color else colors.mutedForeground)
        Words(text, Modifier.weight(1f), color = colors.mutedForeground, maxLines = 1)

        if (added > 0) {
            Words("+$added", style = Type.Small, color = colors.success)
        }

        if (removed > 0) {
            Words("−$removed", style = Type.Small, color = colors.destructiveForeground)
        }

        if (word != null) {
            Words(word, style = Type.Small, color = color)
        } else if (isBusy) {
            Spinner(size = 14.dp)
        }
    }
}

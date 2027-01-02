package os.a.kit.talk

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import os.a.kit.R
import os.a.kit.controls.Glyph
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Type

private const val OPEN_ANGLE = 90f
private const val BUBBLE_SHARE = 0.85f
private val BubbleShape = RoundedCornerShape(Radius.Composer)
private val FoldHeight = 32.dp

private fun Modifier.atMost(share: Float): Modifier = layout { content, limits ->
    val widest = (limits.maxWidth * share).toInt()
    val placed = content.measure(limits.copy(minWidth = 0, maxWidth = widest))

    layout(placed.width, placed.height) { placed.placeRelative(0, 0) }
}

@Composable
fun UserMessage(
    text: String,
    modifier: Modifier = Modifier,
    from: String? = null,
    foot: String? = null,
) {
    val colors = Kit.colors

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(4.dp),
        horizontalAlignment = Alignment.End,
    ) {
        if (from != null) {
            Words(from, Modifier.padding(horizontal = 4.dp), Type.Small, colors.mutedForeground)
        }

        Box(
            Modifier
                .atMost(BUBBLE_SHARE)
                .background(colors.secondary, BubbleShape)
                .padding(horizontal = Space.Edge, vertical = Space.InsetPadY),
        ) {
            SelectionContainer {
                Words(text, style = Type.Reading, color = colors.secondaryForeground)
            }
        }

        if (foot != null) {
            Words(foot, Modifier.padding(horizontal = 4.dp), Type.Small, colors.mutedForeground)
        }
    }
}

@Composable
fun Thought(
    text: String,
    isOpen: Boolean,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val color = Kit.colors.mutedForeground

    Column(modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .heightIn(min = FoldHeight)
                .clip(RoundedCornerShape(Radius.Row))
                .clickable(role = Role.Button, onClick = onToggle)
                .semantics { stateDescription = if (isOpen) "Open" else "Folded" }
                .padding(end = Space.ItemY),
            horizontalArrangement = Arrangement.spacedBy(Space.ItemX),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Glyph(R.drawable.kit_brain)
            Words("Thought", color = color)
            Glyph(
                icon = R.drawable.kit_chevron_right,
                modifier = Modifier.rotate(if (isOpen) OPEN_ANGLE else 0f),
                size = 12.dp,
            )
        }

        if (isOpen) {
            SelectionContainer(Modifier.padding(top = 4.dp, bottom = Space.ItemX)) {
                Words(text.trimEnd(), style = Type.Reading, color = color)
            }
        }
    }
}

@Composable
fun Notice(text: String, modifier: Modifier = Modifier) {
    SelectionContainer(modifier) {
        Words(text.trimEnd(), style = Type.Small, color = Kit.colors.mutedForeground)
    }
}

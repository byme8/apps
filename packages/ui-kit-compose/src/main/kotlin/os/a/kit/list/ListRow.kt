package os.a.kit.list

import androidx.annotation.DrawableRes
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import os.a.kit.R
import os.a.kit.controls.FAINT
import os.a.kit.controls.Glyph
import os.a.kit.controls.TouchSize
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Type

private const val FOLDED_ANGLE = -90f
private const val TITLE_LINES = 2
internal val RowHeight = 56.dp
private val LevelIndent = 20.dp
private val RowShape = RoundedCornerShape(Radius.Button)

@Composable
fun ListRow(
    title: String,
    detail: String,
    mark: Mark,
    onPress: () -> Unit,
    modifier: Modifier = Modifier,
    level: Int = 0,
    isFaint: Boolean = false,
    isStill: Boolean = false,
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .padding(start = Space.RowInsetX + LevelIndent * level, end = Space.RowInsetX)
            .heightIn(min = RowHeight)
            .graphicsLayer { alpha = if (isFaint) FAINT else 1f }
            .clip(RowShape)
            .clickable(role = Role.Button, onClick = onPress)
            .padding(horizontal = Space.ButtonPadX, vertical = Space.InsetPadY),
        verticalArrangement = Arrangement.spacedBy(2.dp, Alignment.CenterVertically),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(Space.InsetPad)) {
            Words(title, Modifier.weight(1f), maxLines = TITLE_LINES)
            MarkSign(mark, Modifier.padding(top = 2.dp), isStill = isStill)
        }

        Words(detail, style = Type.Small, color = Kit.colors.mutedForeground, maxLines = 1)
    }
}

private fun folding(isFolded: Boolean, onToggle: () -> Unit): Modifier = Modifier
    .clickable(role = Role.Button, onClick = onToggle)
    .semantics { stateDescription = if (isFolded) "Folded" else "Open" }

@Composable
fun SectionHeader(
    name: String,
    count: Int,
    isFolded: Boolean,
    onToggle: (() -> Unit)?,
    modifier: Modifier = Modifier,
    mark: Mark = Mark.None,
    @DrawableRes icon: Int? = R.drawable.kit_folder,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = Space.RowInsetX)
            .heightIn(min = TouchSize)
            .clip(RowShape)
            .then(if (onToggle == null) Modifier else folding(isFolded, onToggle))
            .semantics { heading() }
            .padding(horizontal = Space.ButtonPadX),
        horizontalArrangement = Arrangement.spacedBy(Space.ButtonPadX),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        icon?.let { Glyph(it) }
        Words(name, Modifier.weight(1f), style = Type.ControlStrong, maxLines = 1)

        if (isFolded) {
            MarkSign(mark, hasWord = false)
            Words(count.toString(), style = Type.Small, color = Kit.colors.mutedForeground)
        }

        if (onToggle != null) {
            Glyph(
                icon = R.drawable.kit_chevron_down,
                modifier = Modifier.rotate(if (isFolded) FOLDED_ANGLE else 0f),
                size = 14.dp,
            )
        }
    }
}

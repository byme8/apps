package os.a.kit.talk

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import os.a.kit.R
import os.a.kit.controls.Glyph
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

private const val OPEN_ANGLE = 90f
private val LineHeight = 32.dp
private val WidestLine = 240.dp

private fun folding(isOpen: Boolean, onToggle: () -> Unit): Modifier = Modifier
    .clickable(role = Role.Button, onClick = onToggle)
    .semantics { stateDescription = if (isOpen) "Open" else "Folded" }

@Composable
private fun RowScope.Hairline() {
    Box(
        Modifier
            .weight(1f)
            .height(Stroke.Hairline)
            .background(Kit.colors.border),
    )
}

@Composable
fun Divider(
    line: String,
    modifier: Modifier = Modifier,
    text: String? = null,
    isOpen: Boolean = false,
    onToggle: () -> Unit = {},
) {
    val color = Kit.colors.mutedForeground

    Column(modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .heightIn(min = LineHeight)
                .then(if (text == null) Modifier else folding(isOpen, onToggle)),
            horizontalArrangement = Arrangement.spacedBy(Space.ItemX),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Hairline()
            Words(
                text = line,
                modifier = Modifier.widthIn(max = WidestLine),
                style = Type.Small,
                color = color,
                maxLines = 2,
            )

            if (text != null) {
                Glyph(
                    icon = R.drawable.kit_chevron_right,
                    modifier = Modifier.rotate(if (isOpen) OPEN_ANGLE else 0f),
                    size = 12.dp,
                )
            }

            Hairline()
        }

        if (text != null && isOpen) {
            SelectionContainer(Modifier.padding(vertical = Space.ItemX)) {
                Words(text.trimEnd(), style = Type.Reading, color = color)
            }
        }
    }
}

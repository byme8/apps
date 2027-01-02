package os.a.kit.list

import androidx.annotation.DrawableRes
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import os.a.kit.controls.Glyph
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

private val TileSize = 40.dp
private val TileShape = RoundedCornerShape(Radius.Button)
private val WidestText = 320.dp

@Composable
fun EmptyState(
    @DrawableRes icon: Int,
    title: String,
    text: String,
    modifier: Modifier = Modifier,
    action: @Composable () -> Unit = {},
) {
    val colors = Kit.colors

    Column(
        modifier = modifier
            .verticalScroll(rememberScrollState())
            .padding(Space.Gutter),
        verticalArrangement = Arrangement.spacedBy(Space.ItemX, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier
                .padding(bottom = Space.ItemX)
                .size(TileSize)
                .background(colors.popover, TileShape)
                .border(Stroke.Hairline, colors.border, TileShape),
            contentAlignment = Alignment.Center,
        ) {
            Glyph(icon, color = colors.foreground, size = 18.dp)
        }

        Words(title, style = Type.Section.copy(textAlign = TextAlign.Center))
        Words(
            text = text,
            modifier = Modifier.widthIn(max = WidestText),
            style = Type.Control.copy(textAlign = TextAlign.Center),
            color = colors.mutedForeground,
        )
        action()
    }
}

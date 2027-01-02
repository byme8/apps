package os.a.kit.list

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import os.a.kit.R
import os.a.kit.controls.IconButton
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

private val BarHeight = 60.dp

@Composable
fun TopBar(
    title: String,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    below: @Composable () -> Unit = {},
    trailing: @Composable () -> Unit = {},
) {
    val line = Kit.colors.border

    Row(
        modifier = modifier
            .fillMaxWidth()
            .drawBehind {
                val width = Stroke.Hairline.toPx()
                val y = size.height - width / 2

                drawLine(line, Offset(0f, y), Offset(size.width, y), width)
            }
            .heightIn(min = BarHeight)
            .padding(
                start = if (onBack == null) Space.CardPad else 4.dp,
                end = Space.CardPad,
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (onBack != null) {
            IconButton(R.drawable.kit_arrow_left, "Back", onBack)
        }

        Column(
            modifier = Modifier
                .weight(1f)
                .padding(vertical = Space.ItemY),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            Words(
                text = title,
                modifier = Modifier.semantics { heading() },
                style = if (onBack == null) Type.Heading else Type.ControlStrong,
                color = Kit.colors.foregroundStrong,
                maxLines = 1,
            )
            below()
        }

        Box(Modifier.padding(start = Space.InsetPad)) { trailing() }
    }
}

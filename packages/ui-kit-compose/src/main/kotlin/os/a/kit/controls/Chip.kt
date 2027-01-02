package os.a.kit.controls

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

private val ChipHeight = 32.dp
private val ChipShape = RoundedCornerShape(Radius.Button)

@Composable
fun Chip(
    text: String,
    count: Int?,
    isOn: Boolean,
    onChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = Kit.colors
    val touches = remember { MutableInteractionSource() }

    Box(
        modifier = modifier
            .heightIn(min = TouchSize)
            .toggleable(
                value = isOn,
                interactionSource = touches,
                indication = null,
                role = Role.Switch,
                onValueChange = onChange,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Row(
            modifier = Modifier
                .heightIn(min = ChipHeight)
                .clip(ChipShape)
                .background(if (isOn) colors.primary else colors.popover)
                .border(Stroke.Hairline, if (isOn) colors.primary else colors.input, ChipShape)
                .indication(touches, LocalIndication.current)
                .padding(horizontal = Space.ButtonPadX, vertical = Space.ItemY),
            horizontalArrangement = Arrangement.spacedBy(Space.ItemY),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val ink = if (isOn) colors.primaryForeground else colors.foreground
            val faint = if (isOn) colors.primaryForeground else colors.mutedForeground

            Words(text, style = Type.ControlStrong, color = ink)

            if (count != null) {
                Words(count.toString(), style = Type.Small, color = faint)
            }
        }
    }
}

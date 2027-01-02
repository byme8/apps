package os.a.kit.controls

import androidx.annotation.DrawableRes
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

internal const val FAINT = 0.64f

val TouchSize = 48.dp
private val RoundSize = 36.dp
private val IconSize = 20.dp
private val ButtonShape = RoundedCornerShape(Radius.Button)

enum class ButtonLook { Primary, Outline }

@Composable
fun Button(
    text: String,
    onPress: () -> Unit,
    modifier: Modifier = Modifier,
    look: ButtonLook = ButtonLook.Primary,
    isEnabled: Boolean = true,
    isBusy: Boolean = false,
) {
    val colors = Kit.colors
    val isPrimary = look == ButtonLook.Primary
    val ink = if (isPrimary) colors.primaryForeground else colors.foreground

    Row(
        modifier = modifier
            .heightIn(min = TouchSize)
            .graphicsLayer { alpha = if (isEnabled || isBusy) 1f else FAINT }
            .clip(ButtonShape)
            .background(if (isPrimary) colors.primary else colors.popover)
            .border(Stroke.Hairline, if (isPrimary) colors.primary else colors.input, ButtonShape)
            .clickable(enabled = isEnabled && !isBusy, role = Role.Button, onClick = onPress)
            .padding(horizontal = Space.CardPad, vertical = Space.InsetPadY),
        horizontalArrangement = Arrangement.spacedBy(Space.ItemX, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (isBusy) {
            Spinner(ink)
        }

        Words(text, style = Type.ControlStrong, color = ink)
    }
}

@Composable
fun IconButton(
    @DrawableRes icon: Int,
    name: String,
    onPress: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier
            .size(TouchSize)
            .clip(ButtonShape)
            .clickable(role = Role.Button, onClick = onPress)
            .semantics { contentDescription = name },
        contentAlignment = Alignment.Center,
    ) {
        Glyph(icon, color = Kit.colors.foreground, size = IconSize)
    }
}

@Composable
fun RoundButton(
    @DrawableRes icon: Int,
    name: String,
    onPress: () -> Unit,
    modifier: Modifier = Modifier,
    look: ButtonLook = ButtonLook.Primary,
    isEnabled: Boolean = true,
    isBusy: Boolean = false,
) {
    val colors = Kit.colors
    val isPrimary = look == ButtonLook.Primary
    val ink = if (isPrimary) colors.primaryForeground else colors.foreground
    val edge: Color = if (isPrimary) colors.primary else colors.input
    val touches = remember { MutableInteractionSource() }

    Box(
        modifier = modifier
            .size(TouchSize)
            .clickable(
                interactionSource = touches,
                indication = null,
                enabled = isEnabled && !isBusy,
                role = Role.Button,
                onClick = onPress,
            )
            .semantics { contentDescription = name },
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .size(RoundSize)
                .graphicsLayer { alpha = if (isEnabled || isBusy) 1f else FAINT }
                .clip(CircleShape)
                .background(if (isPrimary) colors.primary else colors.popover)
                .border(Stroke.Hairline, edge, CircleShape)
                .indication(touches, LocalIndication.current),
            contentAlignment = Alignment.Center,
        ) {
            if (isBusy) Spinner(ink) else Glyph(icon, color = ink, size = IconSize)
        }
    }
}

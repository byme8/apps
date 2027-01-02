package os.a.kit.controls

import androidx.annotation.DrawableRes
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import os.a.kit.R
import os.a.kit.theme.Kit

private const val TURN = 360f
private const val TURN_MS = 1_000

val GlyphSize = 16.dp

@Composable
fun textHigh(size: Dp): Dp = with(LocalDensity.current) { size.value.sp.toDp() }

@Composable
fun Glyph(
    @DrawableRes icon: Int,
    modifier: Modifier = Modifier,
    color: Color = Kit.colors.mutedForeground,
    size: Dp = GlyphSize,
) {
    Image(
        painter = painterResource(icon),
        contentDescription = null,
        modifier = modifier.size(textHigh(size)),
        colorFilter = ColorFilter.tint(color),
    )
}

@Composable
fun Turning(
    @DrawableRes icon: Int,
    color: Color,
    size: Dp,
    turnMs: Int,
) {
    val angle by rememberInfiniteTransition(label = "turning").animateFloat(
        initialValue = 0f,
        targetValue = TURN,
        animationSpec = infiniteRepeatable(tween(turnMs, easing = LinearEasing)),
        label = "angle",
    )

    Glyph(icon, Modifier.graphicsLayer { rotationZ = angle }, color, size)
}

@Composable
fun Spinner(color: Color = Kit.colors.mutedForeground, size: Dp = GlyphSize) {
    Turning(R.drawable.kit_loader, color, size, TURN_MS)
}

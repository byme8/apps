package os.a.kit.list

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import os.a.kit.controls.textHigh
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space

private const val DIM = 0.4f
private const val HALF_PULSE_MS = 800
private const val LATE_MS = 150L
private const val BUBBLE_SHARE = 0.55f
private val Cosine = CubicBezierEasing(0.37f, 0f, 0.63f, 1f)
private val BarHeight = 8.dp
private val LineGap = 14.dp
private val RowPadY = 12.dp
private val SignWidth = 56.dp
private val BubbleHeight = 38.dp
private val TitleShares = listOf(0.62f, 0.44f, 0.71f, 0.53f)
private val LineShares = listOf(0.92f, 0.84f, 0.58f)

@Composable
fun Skeleton(
    name: String,
    modifier: Modifier = Modifier,
    isLate: Boolean = true,
    content: @Composable ColumnScope.() -> Unit,
) {
    var isDue by remember { mutableStateOf(!isLate) }

    val pulse by rememberInfiniteTransition(label = "skeleton").animateFloat(
        initialValue = 1f,
        targetValue = DIM,
        animationSpec = infiniteRepeatable(
            tween(HALF_PULSE_MS, easing = Cosine),
            RepeatMode.Reverse,
        ),
        label = "pulse",
    )

    LaunchedEffect(Unit) {
        delay(LATE_MS)
        isDue = true
    }

    Column(
        modifier = modifier
            .clearAndSetSemantics {
                contentDescription = name
                liveRegion = LiveRegionMode.Polite
            }
            .graphicsLayer { alpha = if (isDue) pulse else 0f },
        content = content,
    )
}

@Composable
private fun Bar(modifier: Modifier) {
    Box(modifier.height(textHigh(BarHeight)).background(Kit.colors.input, CircleShape))
}

@Composable
fun ListRowSkeleton(at: Int) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = RowHeight)
            .padding(horizontal = Space.RowInsetX + Space.ButtonPadX, vertical = RowPadY),
        verticalArrangement = Arrangement.spacedBy(LineGap, Alignment.CenterVertically),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f)) {
                Bar(Modifier.fillMaxWidth(TitleShares[at % TitleShares.size]))
            }

            Bar(Modifier.width(SignWidth))
        }

        Bar(Modifier.width(SignWidth * 1.5f))
    }
}

@Composable
fun TalkSkeleton() {
    Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(LineGap)) {
        Box(
            Modifier
                .align(Alignment.End)
                .fillMaxWidth(BUBBLE_SHARE)
                .height(textHigh(BubbleHeight))
                .background(Kit.colors.input, RoundedCornerShape(Radius.Composer)),
        )
        Box(Modifier.height(LineGap))

        for (share in LineShares) {
            Bar(Modifier.fillMaxWidth(share))
        }
    }
}

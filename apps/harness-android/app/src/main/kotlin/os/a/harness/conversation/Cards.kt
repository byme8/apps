package os.a.harness.conversation

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import os.a.harness.model.Asked
import os.a.harness.model.Progress
import os.a.harness.model.Step
import os.a.kit.controls.Glyph
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type
import os.a.kit.R as KitR

private val CardShape = RoundedCornerShape(Radius.Card)
private val TallestQuestion = 160.dp

@Composable
private fun Card(
    modifier: Modifier = Modifier,
    edge: Color = Kit.colors.border,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .background(Kit.colors.popover, CardShape)
            .border(Stroke.Hairline, edge, CardShape)
            .padding(horizontal = Space.CardPad, vertical = Space.InsetPad),
        verticalArrangement = Arrangement.spacedBy(Space.ItemY),
        content = content,
    )
}

@Composable
internal fun RequestCard(asked: Asked, others: Int, modifier: Modifier = Modifier) {
    val end = if (others > 0) ", and $others more" else ""

    Card(modifier, Kit.colors.warning) {
        Words(asked.title, Modifier.semantics { heading() }, Type.ControlStrong)

        if (asked.text.isNotBlank()) {
            Box(
                Modifier
                    .weight(1f, fill = false)
                    .heightIn(max = TallestQuestion)
                    .verticalScroll(rememberScrollState()),
            ) {
                Words(asked.text, style = Type.Code)
            }
        }

        Words("Answer on the Mac$end", style = Type.Small, color = Kit.colors.mutedForeground)
    }
}

@Composable
internal fun PageCard(title: String) {
    Card {
        Row(
            horizontalArrangement = Arrangement.spacedBy(Space.ItemX),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Glyph(KitR.drawable.kit_page)
            Words(title, Modifier.weight(1f), Type.ControlStrong, maxLines = 2)
        }
        Words("Open it on the Mac", style = Type.Small, color = Kit.colors.mutedForeground)
    }
}

@Composable
internal fun PlanCard(steps: List<Step>) {
    val done = steps.count { it.progress == Progress.Completed }

    Card {
        Row(
            horizontalArrangement = Arrangement.spacedBy(Space.ItemX),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Words("Plan", style = Type.ControlStrong, color = Kit.colors.foregroundStrong)
            Words(
                text = "$done of ${steps.size} done",
                style = Type.Small,
                color = Kit.colors.mutedForeground,
            )
        }

        for (step in steps) {
            StepRow(step)
        }
    }
}

@Composable
private fun StepRow(step: Step) {
    val colors = Kit.colors

    val (icon, sign, ink) = when (step.progress) {
        Progress.Pending ->
            Triple(KitR.drawable.kit_circle, colors.mutedForeground, colors.foreground)
        Progress.InProgress ->
            Triple(KitR.drawable.kit_chevron_right, colors.accentBrand, colors.foregroundStrong)
        Progress.Completed ->
            Triple(KitR.drawable.kit_check, colors.success, colors.mutedForeground)
    }

    val state = when (step.progress) {
        Progress.Pending -> "Not started"
        Progress.InProgress -> "In progress"
        Progress.Completed -> "Done"
    }

    Row(
        modifier = Modifier.semantics(mergeDescendants = true) { stateDescription = state },
        horizontalArrangement = Arrangement.spacedBy(Space.ItemX),
    ) {
        Glyph(icon, Modifier.padding(top = 3.dp), sign, size = 14.dp)
        Words(step.text, Modifier.weight(1f), color = ink)
    }
}

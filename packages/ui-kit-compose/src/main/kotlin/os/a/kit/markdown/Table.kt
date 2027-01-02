package os.a.kit.markdown

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import os.a.kit.theme.Kit
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

private val WidestCell = 260.dp
private val CellPadX = 12.dp
private val CellPadY = 6.dp

private fun sideOf(align: Align): TextAlign = when (align) {
    Align.Start -> TextAlign.Start
    Align.Center -> TextAlign.Center
    Align.End -> TextAlign.End
}

@Composable
private fun Cell(spans: List<Span>, align: Align, isHead: Boolean, links: Links) {
    val line = Kit.colors.border
    val style = Type.Reading.copy(
        fontWeight = if (isHead) FontWeight.SemiBold else FontWeight.Normal,
        textAlign = sideOf(align),
    )

    Inline(
        spans = spans,
        links = links,
        modifier = Modifier
            .drawBehind {
                val width = Stroke.Hairline.toPx()
                val y = size.height - width / 2

                drawLine(line, Offset(0f, y), Offset(size.width, y), width)
            }
            .padding(horizontal = CellPadX, vertical = CellPadY),
        style = style,
    )
}

@Composable
internal fun TableView(table: Block.Table, links: Links) {
    val columns = table.head.size

    if (columns == 0) {
        return
    }

    Layout(
        modifier = Modifier.horizontalScroll(rememberScrollState()),
        content = {
            for ((at, line) in (listOf(table.head) + table.rows).withIndex()) {
                for (column in 0 until columns) {
                    val align = table.aligns.getOrElse(column) { Align.Start }

                    Cell(line.getOrElse(column) { emptyList() }, align, at == 0, links)
                }
            }
        },
    ) { cells, _ ->
        val lines = cells.chunked(columns)
        val widest = WidestCell.roundToPx()
        val widths = List(columns) { column ->
            lines.maxOf { it[column].maxIntrinsicWidth(Constraints.Infinity) }.coerceAtMost(widest)
        }

        val placed = lines.map { line ->
            val sized = line.zip(widths)
            val height = sized.maxOf { (cell, width) -> cell.maxIntrinsicHeight(width) }

            sized.map { (cell, width) -> cell.measure(Constraints.fixed(width, height)) }
        }

        layout(widths.sum(), placed.sumOf { it.first().height }) {
            var y = 0

            for (line in placed) {
                var x = 0

                for (cell in line) {
                    cell.placeRelative(x, y)
                    x += cell.width
                }

                y += line.first().height
            }
        }
    }
}

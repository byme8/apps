package os.a.kit.markdown

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import os.a.kit.controls.Words
import os.a.kit.controls.textHigh
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.Space
import os.a.kit.theme.Stroke
import os.a.kit.theme.Type

private const val SMALLEST_HEADING = 6
private val BlockGap = 12.dp
private val HeadingGap = 20.dp
private val ItemGap = 4.dp
private val MarkerWidth = 22.dp
private val QuotePad = 12.dp
private val CodeShape = RoundedCornerShape(Radius.Card)

private fun headingOf(level: Int): TextStyle = when (level) {
    1 -> Type.Heading
    2 -> Type.Section
    else -> Type.ReadingStrong
}

@Composable
fun MarkdownView(blocks: List<Block>, links: Links, modifier: Modifier = Modifier) {
    SelectionContainer(modifier) {
        Blocks(blocks, links, BlockGap, Kit.colors.foreground)
    }
}

@Composable
private fun Blocks(blocks: List<Block>, links: Links, gap: Dp, color: Color) {
    Column(Modifier.fillMaxWidth()) {
        for ((at, block) in blocks.withIndex()) {
            val above = when {
                at == 0 -> 0.dp
                block is Block.Heading -> HeadingGap
                else -> gap
            }

            key(at) {
                Box(Modifier.padding(top = above)) { One(block, links, color) }
            }
        }
    }
}

@Composable
private fun One(block: Block, links: Links, color: Color) {
    when (block) {
        is Block.Heading -> Inline(
            spans = block.spans,
            links = links,
            modifier = Modifier.semantics { heading() },
            style = headingOf(block.level),
            color = if (block.level == SMALLEST_HEADING) Kit.colors.mutedForeground else color,
        )

        is Block.Paragraph -> Inline(block.spans, links, color = color)
        is Block.Listing -> Listing(block, links, color)
        is Block.Quote -> Quote(block, links)
        is Block.Code -> Code(block.text)
        is Block.Table -> TableView(block, links)
        Block.Rule -> Box(
            Modifier
                .fillMaxWidth()
                .height(Stroke.Hairline)
                .background(Kit.colors.border),
        )
    }
}

private fun markerOf(list: Block.Listing, item: Item, at: Int): String = when {
    item.isDone != null -> if (item.isDone) "☑" else "☐"
    list.start != null -> "${list.start + at}."
    else -> "•"
}

@Composable
private fun Listing(list: Block.Listing, links: Links, color: Color) {
    Column {
        for ((at, item) in list.items.withIndex()) {
            Row(Modifier.padding(top = if (at == 0) 0.dp else ItemGap)) {
                Words(
                    text = markerOf(list, item, at),
                    modifier = Modifier
                        .widthIn(min = textHigh(MarkerWidth))
                        .padding(end = 6.dp),
                    style = Type.Reading.copy(textAlign = TextAlign.End),
                    color = color,
                )
                Blocks(item.blocks, links, ItemGap, color)
            }
        }
    }
}

@Composable
private fun Quote(quote: Block.Quote, links: Links) {
    val edge = Kit.colors.border

    Box(
        Modifier
            .drawBehind {
                val width = Stroke.Bold.toPx()

                drawLine(edge, Offset(width / 2, 0f), Offset(width / 2, size.height), width)
            }
            .padding(start = QuotePad),
    ) {
        Blocks(quote.blocks, links, BlockGap, Kit.colors.mutedForeground)
    }
}

@Composable
private fun Code(text: String) {
    val colors = Kit.colors

    Box(
        Modifier
            .fillMaxWidth()
            .background(colors.card, CodeShape)
            .border(Stroke.Hairline, colors.border, CodeShape)
            .horizontalScroll(rememberScrollState())
            .padding(Space.InsetPad),
    ) {
        BasicText(text, style = Type.Code.copy(color = colors.foreground), softWrap = false)
    }
}

package os.a.kit.markdown

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import os.a.kit.theme.Kit
import os.a.kit.theme.Radius
import os.a.kit.theme.TextSize
import os.a.kit.theme.Type

private const val CODE = "code"
private val CodeRise = 2.dp
private val CodeSide = 2.dp

private fun styleOf(span: Span): SpanStyle = SpanStyle(
    fontSize = if (span.isCode) TextSize.Monospace else Type.Reading.fontSize,
    fontWeight = if (span.isBold) FontWeight.SemiBold else null,
    fontStyle = if (span.isItalic) FontStyle.Italic else null,
    fontFamily = if (span.isCode) FontFamily.Monospace else null,
    textDecoration = if (span.isStruck) TextDecoration.LineThrough else null,
)

private fun AnnotatedString.Builder.add(span: Span, style: TextStyle) {
    val look = styleOf(span).let { if (span.isCode) it else it.copy(fontSize = style.fontSize) }

    if (span.isCode) {
        pushStringAnnotation(CODE, "")
    }

    withStyle(look) { append(span.text) }

    if (span.isCode) {
        pop()
    }
}

private fun joined(
    spans: List<Span>,
    style: TextStyle,
    linkColor: Color,
    links: Links,
): AnnotatedString = buildAnnotatedString {
    for (span in spans) {
        val open = span.link?.let(links::opens)

        if (open == null) {
            add(span, style)
        } else {
            val look = TextLinkStyles(SpanStyle(color = linkColor))

            withLink(LinkAnnotation.Clickable(span.link, look) { open() }) { add(span, style) }
        }
    }
}

private fun DrawScope.drawBacking(layout: TextLayoutResult, from: Int, to: Int, color: Color) {
    val corner = CornerRadius(Radius.Mark.toPx())
    val side = CodeSide.toPx()

    for (line in layout.getLineForOffset(from)..layout.getLineForOffset(to)) {
        val first = layout.getBoundingBox(maxOf(from, layout.getLineStart(line)))
        val last = layout.getBoundingBox(minOf(to, layout.getLineEnd(line) - 1))
        val left = minOf(first.left, last.left) - side
        val top = layout.getLineTop(line) + CodeRise.toPx()
        val width = maxOf(first.right, last.right) + side - left
        val height = layout.getLineBottom(line) - CodeRise.toPx() - top

        drawRoundRect(color, Offset(left, top), Size(width, height), corner)
    }
}

@Composable
internal fun Inline(
    spans: List<Span>,
    links: Links,
    modifier: Modifier = Modifier,
    style: TextStyle = Type.Reading,
    color: Color = Kit.colors.foreground,
) {
    val linkColor = Kit.colors.accentBrand
    val backing = Kit.colors.muted
    val text = remember(spans, style, linkColor, links) { joined(spans, style, linkColor, links) }
    var layout by remember { mutableStateOf<TextLayoutResult?>(null) }

    BasicText(
        text = text,
        modifier = modifier.drawBehind {
            val shown = layout?.takeIf { it.layoutInput.text == text } ?: return@drawBehind

            for (range in text.getStringAnnotations(CODE, 0, text.length)) {
                if (range.end > range.start) {
                    drawBacking(shown, range.start, range.end - 1, backing)
                }
            }
        },
        style = style.copy(color = color),
        onTextLayout = { layout = it },
    )
}

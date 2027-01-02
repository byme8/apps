package os.a.harness.text

import os.a.kit.markdown.Align
import os.a.kit.markdown.Block
import os.a.kit.markdown.Item
import os.a.kit.markdown.Span
import os.a.harness.remote.Align as RustAlign
import os.a.harness.remote.Block as RustBlock
import os.a.harness.remote.Item as RustItem
import os.a.harness.remote.Span as RustSpan

private fun RustSpan.toKit(): Span = Span(
    text = text,
    isBold = style.bold,
    isItalic = style.italic,
    isStruck = style.strike,
    isCode = style.code,
    link = link,
)

private fun RustAlign.toKit(): Align = when (this) {
    RustAlign.START -> Align.Start
    RustAlign.CENTER -> Align.Center
    RustAlign.END -> Align.End
}

private fun RustItem.toKit(): Item = Item(task, blocks.map(RustBlock::toKit))

private fun List<RustSpan>.spans(): List<Span> = map(RustSpan::toKit)

internal fun RustBlock.toKit(): Block = when (this) {
    is RustBlock.Heading -> Block.Heading(level.toInt(), spans.spans())
    is RustBlock.Paragraph -> Block.Paragraph(spans.spans())
    is RustBlock.Listing -> Block.Listing(start?.toLong(), items.map(RustItem::toKit))
    is RustBlock.Quote -> Block.Quote(blocks.map(RustBlock::toKit))
    is RustBlock.Code -> Block.Code(text, language)
    is RustBlock.Table -> Block.Table(
        aligns = aligns.map(RustAlign::toKit),
        head = head.map { it.spans() },
        rows = rows.map { row -> row.map { it.spans() } },
    )
    RustBlock.Rule -> Block.Rule
}

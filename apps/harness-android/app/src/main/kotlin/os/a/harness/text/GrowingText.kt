package os.a.harness.text

import os.a.harness.remote.markdown
import os.a.kit.markdown.Block
import os.a.harness.remote.Block as RustBlock

internal class GrowingText {
    private var text = ""
    private var settled = emptyList<Block>()
    private var from = 0
    private var isWhole = false
    private var blocks = emptyList<Block>()

    fun read(next: String, isEnded: Boolean): List<Block> {
        if (next == text && (isWhole || !isEnded)) {
            return blocks
        }

        if (isEnded || !next.startsWith(text)) {
            settled = emptyList()
            from = 0
        }

        val parsed = markdown(next.substring(from))
        val added = parsed.blocks.map(RustBlock::toKit)

        text = next
        isWhole = from == 0
        blocks = settled + added
        settled = settled + added.take(parsed.settled.toInt())
        from += parsed.last.toInt()

        return blocks
    }
}

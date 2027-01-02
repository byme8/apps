package os.a.kit.markdown

data class Span(
    val text: String,
    val isBold: Boolean = false,
    val isItalic: Boolean = false,
    val isStruck: Boolean = false,
    val isCode: Boolean = false,
    val link: String? = null,
)

data class Item(val isDone: Boolean?, val blocks: List<Block>)

enum class Align { Start, Center, End }

sealed interface Block {
    data class Heading(val level: Int, val spans: List<Span>) : Block

    data class Paragraph(val spans: List<Span>) : Block

    data class Listing(val start: Long?, val items: List<Item>) : Block

    data class Quote(val blocks: List<Block>) : Block

    data class Code(val text: String, val language: String?) : Block

    data class Table(
        val aligns: List<Align>,
        val head: List<List<Span>>,
        val rows: List<List<List<Span>>>,
    ) : Block

    data object Rule : Block
}

fun interface Links {
    fun opens(address: String): (() -> Unit)?
}

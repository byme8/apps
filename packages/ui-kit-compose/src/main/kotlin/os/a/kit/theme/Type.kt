package os.a.kit.theme

import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.times

private const val HEADING_LINE = 1.35f
private const val CODE_LINE = 1.5f
private const val DIGITS_APART = 0.06f
private val DigitsSize = 44.sp

object Type {
    val Reading = styleOf(TextSize.Reading, TextSize.LineReading)
    val Control = styleOf(TextSize.Control, TextSize.LineControl)
    val ControlStrong = styleOf(TextSize.Control, TextSize.LineControl, FontWeight.Medium)
    val Small = styleOf(TextSize.Small, TextSize.LineSmall)
    val SmallStrong = styleOf(TextSize.Small, TextSize.LineSmall, FontWeight.Medium)
    val Heading = headingOf(TextSize.Heading)
    val Section = headingOf(TextSize.Section)
    val ReadingStrong = headingOf(TextSize.Reading)
    val Code = styleOf(TextSize.Monospace, CODE_LINE * TextSize.Monospace)
        .copy(fontFamily = FontFamily.Monospace)

    val Digits = headingOf(DigitsSize).copy(
        fontFeatureSettings = "tnum",
        letterSpacing = DIGITS_APART.em,
        textAlign = TextAlign.Center,
    )

    private fun headingOf(size: TextUnit): TextStyle =
        styleOf(size, HEADING_LINE * size, FontWeight.SemiBold)

    private fun styleOf(
        size: TextUnit,
        line: TextUnit,
        weight: FontWeight = FontWeight.Normal,
    ): TextStyle = TextStyle(
        fontSize = size,
        lineHeight = line,
        fontWeight = weight,
        lineHeightStyle = LineHeightStyle(
            alignment = LineHeightStyle.Alignment.Center,
            trim = LineHeightStyle.Trim.None,
        ),
    )
}

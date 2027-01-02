package os.a.kit.theme

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Immutable
class Palette(
    val background: Color,
    val foreground: Color,
    val foregroundStrong: Color,
    val card: Color,
    val cardForeground: Color,
    val popover: Color,
    val popoverForeground: Color,
    val secondary: Color,
    val secondaryForeground: Color,
    val muted: Color,
    val mutedForeground: Color,
    val accent: Color,
    val accentForeground: Color,
    val accentBrand: Color,
    val primary: Color,
    val primaryForeground: Color,
    val destructive: Color,
    val destructiveForeground: Color,
    val stop: Color,
    val warning: Color,
    val success: Color,
    val info: Color,
    val asking: Color,
    val border: Color,
    val input: Color,
    val ring: Color,
    val control: Color,
    val controlHover: Color,
    val selection: Color,
)

internal val LightPalette = Palette(
    background = Color(0xFFFCFCFC),
    foreground = Color(0xFF18181B),
    foregroundStrong = Color(0xFF09090B),
    card = Color(0xFFFAFAFA),
    cardForeground = Color(0xFF18181B),
    popover = Color(0xFFFFFFFF),
    popoverForeground = Color(0xFF18181B),
    secondary = Color(0xFFEBEBED),
    secondaryForeground = Color(0xFF18181B),
    muted = Color(0xFFEBEBED),
    mutedForeground = Color(0xFF696972),
    accent = Color(0x0F000000),
    accentForeground = Color(0xFF18181B),
    accentBrand = Color(0xFF1B4ED8),
    primary = Color(0xFF1B4ED8),
    primaryForeground = Color(0xFFFFFFFF),
    destructive = Color(0xFFE42831),
    destructiveForeground = Color(0xFFC10007),
    stop = Color(0xFFFB414A),
    warning = Color(0xFFB34A00),
    success = Color(0xFF007A55),
    info = Color(0xFF1B4ED8),
    asking = Color(0xFF4F39F6),
    border = Color(0xFFE4E4E7),
    input = Color(0xFFD4D4D8),
    ring = Color(0xFF1B4ED8),
    control = Color(0xFFFFFFFF),
    controlHover = Color(0xFFF4F4F5),
    selection = Color(0x331B4ED8),
)

internal val DarkPalette = Palette(
    background = Color(0xFF000000),
    foreground = Color(0xFFF5F5F5),
    foregroundStrong = Color(0xFFFFFFFF),
    card = Color(0xFF0A0A0A),
    cardForeground = Color(0xFFF5F5F5),
    popover = Color(0xFF111111),
    popoverForeground = Color(0xFFF5F5F5),
    secondary = Color(0xFF1E1E1E),
    secondaryForeground = Color(0xFFF5F5F5),
    muted = Color(0xFF1E1E1E),
    mutedForeground = Color(0xFFA1A1A1),
    accent = Color(0x1AFFFFFF),
    accentForeground = Color(0xFFF5F5F5),
    accentBrand = Color(0xFF5080F3),
    primary = Color(0xFF346BF1),
    primaryForeground = Color(0xFFFFFFFF),
    destructive = Color(0xFFDA3940),
    destructiveForeground = Color(0xFFFF6467),
    stop = Color(0xFFE23B43),
    warning = Color(0xFFFFB900),
    success = Color(0xFF00BC7D),
    info = Color(0xFF5080F3),
    asking = Color(0xFFA3B3FF),
    border = Color(0xFF242424),
    input = Color(0x1CFFFFFF),
    ring = Color(0xFF5080F3),
    control = Color(0x09FFFFFF),
    controlHover = Color(0xFF1E1E1E),
    selection = Color(0x425080F3),
)

object TextSize {
    val ScreenTitle = 28.sp
    val Heading = 20.sp
    val Section = 16.sp
    val Body = 13.sp
    val Monospace = 12.5.sp
    val Small = 12.sp
    val Reading = 14.sp
    val Control = 14.sp
    val LineControl = 20.sp
    val LineBody = 18.sp
    val LineSmall = 16.sp
    val LineReading = 22.75.sp
}

object Space {
    val Edge = 14.dp
    val ItemX = 8.dp
    val ItemY = 6.dp
    val ButtonPadX = 10.dp
    val ControlPadX = 9.dp
    val ControlHeight = 28.dp
    val WideButtonHeight = 32.dp
    val RowInsetX = 6.dp
    val Gutter = 20.dp
    val CardPad = 16.dp
    val WindowMargin = 20.dp
    val InsetPad = 12.dp
    val InsetPadY = 8.dp
}

object Radius {
    val Row = 6.dp
    val Button = 8.dp
    val Field = 8.dp
    val Card = 12.dp
    val Menu = 8.dp
    val Tip = 6.dp
    val Dialog = 16.dp
    val Composer = 16.dp
    val Inset = 12.dp
    val Mark = 4.dp
}

object Stroke {
    val Hairline = 1.dp
    val Bold = 2.dp
}

package os.a.kit.theme

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf

private val LocalPalette = staticCompositionLocalOf { LightPalette }

object Kit {
    val colors: Palette
        @Composable
        @ReadOnlyComposable
        get() = LocalPalette.current
}

@Composable
fun KitTheme(isDark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val palette = if (isDark) DarkPalette else LightPalette

    CompositionLocalProvider(
        LocalPalette provides palette,
        LocalIndication provides PressFill(palette.accent),
        LocalTextSelectionColors provides TextSelectionColors(palette.primary, palette.selection),
        content = content,
    )
}

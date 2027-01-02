package os.a.harness

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Type

@Composable
fun KeyRefusedScreen() {
    Page {
        Title("Harness is locked")
        Words(
            text = "The phone does not give the key of Harness yet. It is tried again by itself.",
            style = Type.Reading,
            color = Kit.colors.mutedForeground,
        )
    }
}

@Composable
private fun Page(content: @Composable ColumnScope.() -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Kit.colors.background)
            .safeDrawingPadding()
            .padding(Space.Gutter),
        verticalArrangement = Arrangement.spacedBy(Space.ItemX),
        content = content,
    )
}

@Composable
private fun Title(text: String) {
    Words(
        text = text,
        modifier = Modifier.semantics { heading() },
        style = Type.Heading,
        color = Kit.colors.foregroundStrong,
    )
}

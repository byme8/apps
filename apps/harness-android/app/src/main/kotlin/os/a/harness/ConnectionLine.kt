package os.a.harness

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import os.a.harness.model.Connection
import os.a.kit.controls.Spinner
import os.a.kit.controls.Words
import os.a.kit.theme.Kit
import os.a.kit.theme.Space
import os.a.kit.theme.Type

@Composable
fun ConnectionLine(connection: Connection, modifier: Modifier = Modifier) {
    val colors = Kit.colors

    val (text, color) = when (connection) {
        Connection.Live -> return
        Connection.Connecting -> "Connecting to the Mac" to colors.mutedForeground
        is Connection.Offline -> "The Mac cannot be reached" to colors.warning
        is Connection.Refused -> connection.why to colors.destructiveForeground
    }

    Row(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        horizontalArrangement = Arrangement.spacedBy(Space.ItemY),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (connection == Connection.Connecting) {
            Spinner(size = 12.dp)
        }

        Words(text, style = Type.Small, color = color)
    }
}

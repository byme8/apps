package os.a.harness

import android.content.Context
import android.text.format.DateUtils
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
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

private fun offlineText(context: Context, since: Long?): String {
    if (since == null) {
        return "offline"
    }

    val day = if (DateUtils.isToday(since)) 0 else DateUtils.FORMAT_SHOW_DATE
    val flags = DateUtils.FORMAT_SHOW_TIME or DateUtils.FORMAT_ABBREV_ALL or day

    return "offline since ${DateUtils.formatDateTime(context, since, flags)}"
}

@Composable
fun MacLine(mac: String, connection: Connection) {
    val colors = Kit.colors

    val (state, color) = when (connection) {
        Connection.Live -> null to colors.mutedForeground
        Connection.Connecting -> "connecting" to colors.mutedForeground
        is Connection.Offline ->
            offlineText(LocalContext.current, connection.since) to colors.warning
        is Connection.Refused -> null to colors.destructiveForeground
    }

    Column(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(Space.ItemY),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Words(
                text = mac,
                modifier = Modifier.weight(1f, fill = false),
                style = Type.Small,
                color = colors.mutedForeground,
                maxLines = 1,
            )

            if (connection == Connection.Connecting) {
                Spinner(size = 12.dp)
            }

            state?.let { Words(it, style = Type.Small, color = color, maxLines = 1) }
        }

        if (connection is Connection.Refused) {
            Words(connection.why, style = Type.Small, color = color)
        }
    }
}

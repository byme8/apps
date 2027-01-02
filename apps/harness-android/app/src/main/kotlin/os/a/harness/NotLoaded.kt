package os.a.harness

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import os.a.harness.model.Connection
import os.a.kit.list.EmptyState
import os.a.kit.R as KitR

fun canLoad(connection: Connection): Boolean =
    connection == Connection.Live || connection == Connection.Connecting

@Composable
fun NotLoaded(text: String, modifier: Modifier = Modifier) {
    EmptyState(
        icon = KitR.drawable.kit_monitor,
        title = "Not loaded",
        text = text,
        modifier = modifier,
    )
}

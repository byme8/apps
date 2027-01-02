package os.a.harness.conversation

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import os.a.kit.markdown.Links

private const val THREAD = "thread:"
private val Outside = listOf("http://", "https://", "mailto:")

private fun open(address: String, browser: UriHandler) {
    try {
        browser.openUri(address)
    } catch (_: IllegalArgumentException) {
        return
    }
}

@Composable
internal fun rememberLinks(threads: Set<Long>, onThread: (Long) -> Unit): Links {
    val browser = LocalUriHandler.current
    val go by rememberUpdatedState(onThread)

    return remember(browser, threads) {
        Links { address ->
            when {
                address.startsWith(THREAD) ->
                    address.removePrefix(THREAD)
                        .toLongOrNull()
                        ?.takeIf { it in threads }
                        ?.let { number -> { go(number) } }
                Outside.any { address.startsWith(it, ignoreCase = true) } ->
                    ({ open(address, browser) })
                else -> null
            }
        }
    }
}

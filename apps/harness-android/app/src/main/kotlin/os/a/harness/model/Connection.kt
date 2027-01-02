package os.a.harness.model

sealed interface Connection {
    data object Live : Connection

    data object Connecting : Connection

    data class Offline(val since: Long? = null) : Connection

    data class Refused(val why: String) : Connection
}

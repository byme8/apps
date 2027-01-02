package os.a.harness.model

sealed interface Pairing {
    data object Ready : Pairing

    data object Connecting : Pairing

    data class Waiting(val digits: String) : Pairing

    data class Failed(val why: String) : Pairing
}

package os.a.harness.model

sealed interface Shown {
    data object Opening : Shown

    data object KeyRefused : Shown

    data class Unpaired(val pairing: Pairing) : Shown

    data class Paired(
        val mac: String,
        val connection: Connection,
        val threads: List<Section>?,
    ) : Shown
}

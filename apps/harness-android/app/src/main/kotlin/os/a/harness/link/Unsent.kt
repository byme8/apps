package os.a.harness.link

import java.io.File
import org.json.JSONException
import org.json.JSONObject

private const val FOLDER = "unsent"
private const val NAME = "unsent-"

data class Outgoing(val id: String, val run: String, val text: String)

data class Unsent(
    val thread: Long,
    val typed: String = "",
    val isUnsure: Boolean = false,
    val outgoing: Outgoing? = null,
) {
    val isEmpty get() = typed.isEmpty() && outgoing == null
}

class UnsentFiles(parent: File) {
    private val folder = File(parent, FOLDER)
    private val sealed = Sealed(folder)

    fun readAll(mac: String): List<Unsent>? {
        val names = folder.list().orEmpty().filter { numberIn(it) != null }

        return names.mapNotNull { name ->
            when (val kept = sealed.read(name)) {
                Kept.Refused -> return null
                Kept.Nothing -> null
                Kept.Lost -> dropped(name)
                is Kept.Found -> unsentIn(kept.bytes, mac)
                    ?.takeIf { it.thread == numberIn(name) }
                    ?: dropped(name)
            }
        }
    }

    fun write(mac: String, unsent: Unsent): Boolean {
        val name = NAME + unsent.thread

        if (unsent.isEmpty) {
            sealed.delete(name)

            return !File(folder, name).exists()
        }

        return sealed.write(name, textOf(mac, unsent).toByteArray())
    }

    fun wipe() {
        folder.deleteRecursively()
    }

    private fun dropped(name: String): Unsent? {
        sealed.delete(name)

        return null
    }

    private fun numberIn(name: String): Long? =
        name.takeIf { it.startsWith(NAME) }?.removePrefix(NAME)?.toLongOrNull()
}

private fun textOf(mac: String, unsent: Unsent): String {
    val outgoing = unsent.outgoing?.let {
        JSONObject().put("id", it.id).put("run", it.run).put("text", it.text)
    }

    return JSONObject()
        .put("mac", mac)
        .put("thread", unsent.thread)
        .put("typed", unsent.typed)
        .put("isUnsure", unsent.isUnsure)
        .putOpt("outgoing", outgoing)
        .toString()
}

private fun unsentIn(bytes: ByteArray, mac: String): Unsent? = try {
    val read = JSONObject(bytes.decodeToString())

    val outgoing = read.optJSONObject("outgoing")?.let {
        Outgoing(it.getString("id"), it.getString("run"), it.getString("text"))
    }

    Unsent(
        thread = read.getLong("thread"),
        typed = read.getString("typed"),
        isUnsure = read.getBoolean("isUnsure"),
        outgoing = outgoing,
    ).takeIf { read.getString("mac") == mac }
} catch (_: JSONException) {
    null
}

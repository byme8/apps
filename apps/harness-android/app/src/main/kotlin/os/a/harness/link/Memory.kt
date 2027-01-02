package os.a.harness.link

import android.os.Handler
import android.os.Looper
import java.io.File
import java.util.concurrent.Executors
import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject
import os.a.harness.remote.Mac
import os.a.harness.remote.newKey

private const val KEY = "key"
private const val MAC = "mac"

sealed interface Known {
    data object Nobody : Known

    data object Refused : Known

    data object Lost : Known

    class Paired(val key: ByteArray, val mac: Mac) : Known
}

class Memory(folder: File) {
    private val sealed = Sealed(folder)
    private val unsent = UnsentFiles(folder)
    private val main = Handler(Looper.getMainLooper())
    private val work = Executors.newSingleThreadExecutor { Thread(it, "memory") }

    fun read(then: (Known) -> Unit) = aside(then) {
        known().also {
            if (it == Known.Nobody || it == Known.Lost) {
                unsent.wipe()
            }
        }
    }

    private fun known(): Known = when (val mac = sealed.read(MAC)) {
        Kept.Nothing -> Known.Nobody
        Kept.Refused -> Known.Refused
        Kept.Lost -> Known.Lost
        is Kept.Found -> withKey(macOf(mac.bytes))
    }

    private fun withKey(mac: Mac?): Known = when (val key = sealed.read(KEY)) {
        Kept.Refused -> Known.Refused
        Kept.Nothing, Kept.Lost -> Known.Lost
        is Kept.Found -> if (mac == null) Known.Lost else Known.Paired(key.bytes, mac)
    }

    fun keyToPair(then: (ByteArray?) -> Unit) = aside(then) {
        when (val key = sealed.read(KEY)) {
            is Kept.Found -> key.bytes
            Kept.Refused -> null
            Kept.Nothing, Kept.Lost -> newKey().takeIf { sealed.write(KEY, it) }
        }
    }

    fun save(mac: Mac, then: (Boolean) -> Unit) = aside(then) {
        sealed.write(MAC, textOf(mac).toByteArray())
    }

    fun unsent(mac: String, then: (List<Unsent>?) -> Unit) = aside(then) { unsent.readAll(mac) }

    fun keep(mac: String, one: Unsent, then: (Boolean) -> Unit) = aside(then) { unsent.write(mac, one) }

    fun forgetMac() {
        work.execute {
            unsent.wipe()
            sealed.delete(MAC)
        }
    }

    private fun <T> aside(then: (T) -> Unit, find: () -> T) {
        work.execute {
            val found = find()

            main.post { then(found) }
        }
    }
}

private fun textOf(mac: Mac): String = JSONObject()
    .put("key", mac.key)
    .put("name", mac.name)
    .put("addresses", JSONArray(mac.addresses))
    .toString()

private fun macOf(bytes: ByteArray): Mac? = try {
    val read = JSONObject(bytes.decodeToString())
    val addresses = read.getJSONArray("addresses")

    Mac(
        key = read.getString("key"),
        name = read.getString("name"),
        addresses = List(addresses.length()) { addresses.getString(it) },
    )
} catch (_: JSONException) {
    null
}

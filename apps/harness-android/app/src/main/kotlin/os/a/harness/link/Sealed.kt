package os.a.harness.link

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.security.GeneralSecurityException
import java.security.KeyStore
import java.security.ProviderException
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private const val STORE = "AndroidKeyStore"
private const val ALIAS = "harness"
private const val CIPHER = "AES/GCM/NoPadding"
private const val KEY_BITS = 256
private const val TAG_BITS = 128
private const val IV_BYTES = 12
private const val VERSION: Byte = 1

sealed interface Kept {
    class Found(val bytes: ByteArray) : Kept

    data object Nothing : Kept

    data object Refused : Kept

    data object Lost : Kept
}

class Sealed(private val folder: File) {
    fun read(name: String): Kept {
        val whole = try {
            AtomicFile(File(folder, name)).readFully()
        } catch (_: FileNotFoundException) {
            return Kept.Nothing
        } catch (_: IOException) {
            return Kept.Refused
        }

        if (whole.size <= 1 + IV_BYTES || whole[0] != VERSION) {
            return Kept.Lost
        }

        return opened(name, whole)
    }

    private fun opened(name: String, whole: ByteArray): Kept = try {
        val key = storedKey()

        if (key == null) {
            Kept.Lost
        } else {
            val cipher = Cipher.getInstance(CIPHER)

            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, whole, 1, IV_BYTES))
            cipher.updateAAD(label(name))
            Kept.Found(cipher.doFinal(whole, 1 + IV_BYTES, whole.size - 1 - IV_BYTES))
        }
    } catch (_: AEADBadTagException) {
        Kept.Lost
    } catch (_: KeyPermanentlyInvalidatedException) {
        Kept.Lost
    } catch (_: GeneralSecurityException) {
        Kept.Refused
    } catch (_: ProviderException) {
        Kept.Refused
    } catch (_: IOException) {
        Kept.Refused
    }

    fun write(name: String, bytes: ByteArray): Boolean {
        val sealed = try {
            val cipher = Cipher.getInstance(CIPHER)

            cipher.init(Cipher.ENCRYPT_MODE, storedKey() ?: newKey())
            cipher.updateAAD(label(name))
            byteArrayOf(VERSION) + cipher.iv + cipher.doFinal(bytes)
        } catch (_: GeneralSecurityException) {
            return false
        } catch (_: ProviderException) {
            return false
        } catch (_: IOException) {
            return false
        }

        return put(AtomicFile(File(folder, name)), sealed)
    }

    private fun put(file: AtomicFile, sealed: ByteArray): Boolean {
        val out = try {
            file.startWrite()
        } catch (_: IOException) {
            return false
        }

        return try {
            out.write(sealed)
            file.finishWrite(out)
            true
        } catch (_: IOException) {
            file.failWrite(out)
            false
        }
    }

    fun delete(name: String) {
        AtomicFile(File(folder, name)).delete()
    }

    private fun label(name: String): ByteArray = "harness $VERSION $name".toByteArray()

    private fun storedKey(): SecretKey? {
        val store = KeyStore.getInstance(STORE).apply { load(null) }

        return store.getKey(ALIAS, null) as SecretKey?
    }

    private fun newKey(): SecretKey {
        val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT

        val spec = KeyGenParameterSpec.Builder(ALIAS, purposes)
            .setKeySize(KEY_BITS)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .build()

        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE)
            .apply { init(spec) }
            .generateKey()
    }
}

package io.github.chanurholis.spin.data

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import uniffi.spin_core.Platform
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The sign-in and tokens, in files only a key in this phone's Keystore opens.
 * The core calls this from its own threads.
 */
class Secrets(context: Context) : Platform {
    private val folder = context.noBackupFilesDir.resolve("secrets")

    private fun file(name: String) =
        File(folder, Base64.encodeToString(name.toByteArray(), Base64.URL_SAFE or Base64.NO_WRAP or Base64.NO_PADDING))

    private val key: SecretKey by lazy {
        val store = KeyStore.getInstance(STORE).apply { load(null) }
        (store.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.secretKey
            ?: KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE).run {
                init(
                    KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                        .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                        .setKeySize(256)
                        .build(),
                )
                generateKey()
            }
    }

    override fun secret(name: String): ByteArray? = try {
        file(name).takeIf { it.exists() }?.readBytes()?.let { saved ->
            Cipher.getInstance(CIPHER).run {
                init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, saved, 0, IV))
                doFinal(saved, IV, saved.size - IV)
            }
        }
    } catch (e: Exception) {
        // A key lost to a system update or a cleared lock screen: as good as signed out.
        Log.w(TAG, "$name can't be read", e)
        null
    }

    override fun setSecret(name: String, value: ByteArray): Boolean = try {
        val saved = Cipher.getInstance(CIPHER).run {
            init(Cipher.ENCRYPT_MODE, key)
            iv + doFinal(value)
        }
        folder.mkdirs()
        val part = File(folder, file(name).name + ".part")
        part.writeBytes(saved)
        part.renameTo(file(name))
    } catch (e: Exception) {
        Log.w(TAG, "$name can't be saved", e)
        false
    }

    override fun deleteSecret(name: String) {
        file(name).delete()
    }

    override fun log(warning: Boolean, line: String) {
        if (warning) Log.w(TAG, line) else Log.i(TAG, line)
    }

    private companion object {
        const val TAG = "Spin"
        const val STORE = "AndroidKeyStore"
        const val ALIAS = "spin-secrets"
        const val CIPHER = "AES/GCM/NoPadding"
        const val IV = 12
    }
}

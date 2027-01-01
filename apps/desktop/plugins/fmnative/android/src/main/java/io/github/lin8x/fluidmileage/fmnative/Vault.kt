package io.github.lin8x.fluidmileage.fmnative

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONArray
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

/** AES-GCM from the system's own crypto library: a random 12-byte nonce, then the text. */
private fun seal(k: SecretKey, v: ByteArray): ByteArray = Cipher.getInstance("AES/GCM/NoPadding").run { init(Cipher.ENCRYPT_MODE, k); iv + doFinal(v) }
private fun unseal(k: SecretKey, v: ByteArray): ByteArray =
    Cipher.getInstance("AES/GCM/NoPadding").run { init(Cipher.DECRYPT_MODE, k, GCMParameterSpec(128, v, 0, 12)); doFinal(v, 12, v.size - 12) }
private fun b64(v: ByteArray) = Base64.encodeToString(v, Base64.NO_WRAP)
private fun unb64(v: String) = Base64.decode(v, Base64.NO_WRAP)

/** Small secrets, locked with a key that never leaves the phone's key store. */
object Vault {
    private const val ALIAS = "fluidmileage"
    private fun prefs(c: Context) = c.getSharedPreferences("fm.vault", Context.MODE_PRIVATE)

    @Synchronized
    private fun master(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply {
            init(KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setKeySize(256).build())
        }.generateKey()
    }
    fun get(c: Context, name: String): String? = prefs(c).getString(name, null)?.let { String(unseal(master(), unb64(it))) }
    /** Waits until it is really on disk, because losing a key means losing the drives. */
    fun put(c: Context, name: String, v: String) {
        check(prefs(c).edit().putString(name, b64(seal(master(), v.toByteArray()))).commit()) { "The key could not be saved" }
    }
}

/** Location points waiting for the app to open. One encrypted line each, so a crash can only lose the last one. */
object Points {
    private var key: SecretKey? = null
    private fun file(c: Context) = File(c.noBackupFilesDir, "points")
    // The key store is slow, so it only guards this key, which guards the points.
    private fun key(c: Context): SecretKey = key ?: run {
        val hex = Vault.get(c, "points") ?: b64(ByteArray(32).also { SecureRandom().nextBytes(it) }).also { Vault.put(c, "points", it) }
        SecretKeySpec(unb64(hex), "AES").also { key = it }
    }
    @Synchronized
    fun add(c: Context, t: Long, lat: Double, lng: Double, acc: Float, speed: Float) {
        file(c).appendText(b64(seal(key(c), JSONArray(listOf(t, lat, lng, acc.toDouble(), speed.toDouble())).toString().toByteArray())) + "\n")
    }
    private fun lines(c: Context): List<Pair<String, JSONArray>> {
        val f = file(c)
        if (!f.exists()) return listOf()
        val k = key(c)
        return f.readLines().mapNotNull { l -> try { l to JSONArray(String(unseal(k, unb64(l)))) } catch (_: Exception) { null } }
    }
    @Synchronized
    fun all(c: Context) = JSONArray().apply { lines(c).forEach { put(it.second) } }
    /** Forgets the points up to this time, once the app has them in its own database. */
    @Synchronized
    fun done(c: Context, upTo: Long) {
        val rest = lines(c).filter { it.second.getLong(0) > upTo }
        if (rest.isEmpty()) { file(c).delete(); return }
        val tmp = File(c.noBackupFilesDir, "points.tmp")
        tmp.writeText(rest.joinToString("") { it.first + "\n" })
        tmp.renameTo(file(c))
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:31:37.300304
+ Revised: 	2026/12/26 21:10:16.668498
*/

package dev.dioxus.main

import android.content.ContentValues
import android.content.Context
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.MediaStore
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.addCallback
import androidx.activity.enableEdgeToEdge
import androidx.annotation.Keep
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

typealias BuildConfig = com.breren.trebris.BuildConfig

/**
 * The app's only activity: the page fills the whole screen, under the status and navigation bars.
 *
 * The page keeps its controls clear of the bars itself, with the sizes `Bars` gives it: the web view's own
 * `env(safe-area-inset-*)` counts only the camera's cutout. Named in Dioxus.toml, because dx writes the Android
 * project again at every build.
 */
class MainActivity : WryActivity() {
    private val bars = Bars()
    private var page: WebView? = null

    /** Off, or the web view's own way back would come before `back()`. */
    override val handleBackNavigation = false

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
        }
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this) { back() }
    }

    override fun onWebViewCreate(webView: WebView) {
        page = webView
        // the window's own colour shows until the page paints, instead of the web view's white
        webView.setBackgroundColor(Color.TRANSPARENT)
        webView.addJavascriptInterface(bars, "TrebrisBars")
        webView.addJavascriptInterface(Files(), "TrebrisFiles")
        ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
            val covered = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or
                    WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime(),
            )
            val density = view.resources.displayMetrics.density
            bars.top = covered.top / density
            bars.bottom = covered.bottom / density
            webView.evaluateJavascript("window.dispatchEvent(new Event('trebrisbars'))", null)
            WindowInsetsCompat.CONSUMED
        }
    }

    /** The secret kept under `name`, or null. Rust calls these two by name (crates/platform/vault/src/android.rs). */
    @Keep
    fun readSecret(name: String): ByteArray? = Vault(this).read(name)

    @Keep
    fun writeSecret(name: String, secret: ByteArray) = Vault(this).write(name, secret)

    /**
     * Back presses the screen's own way back, the element marked `data-back`. Without one the app goes to the
     * background, never to its end: the Rust side can't survive the activity being destroyed.
     */
    private fun back() {
        val press = "(() => { const b = [...document.querySelectorAll('[data-back]')].pop(); b?.click(); return !!b; })()"
        val shown = page ?: return
        shown.evaluateJavascript(press) { pressed -> if (pressed != "true") moveTaskToBack(true) }
    }

    /** What the page can ask of the bars. The page calls it on a thread of the web view's own. */
    inner class Bars {
        @Volatile var top = 0f

        @Volatile var bottom = 0f

        /** The height the status bar covers, in CSS pixels. */
        @JavascriptInterface
        fun top(): Float = top

        /** The height the navigation bar or the keyboard covers, in CSS pixels. */
        @JavascriptInterface
        fun bottom(): Float = bottom

        /** Draws the bars' icons dark, for a light page, or light. */
        @JavascriptInterface
        fun icons(dark: Boolean) {
            runOnUiThread {
                WindowCompat.getInsetsController(window, window.decorView).apply {
                    isAppearanceLightStatusBars = dark
                    isAppearanceLightNavigationBars = dark
                }
            }
        }
    }

    /** Files for the person to keep. */
    inner class Files {
        /** Saves `text` as `name` in Downloads; answers whether it could. */
        @JavascriptInterface
        fun save(name: String, text: String): Boolean = runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                val about = ContentValues().apply { put(MediaStore.Downloads.DISPLAY_NAME, name) }
                val place = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, about)!!
                contentResolver.openOutputStream(place)!!.use { it.write(text.toByteArray()) }
            } else {
                // older phones let an app write only in its own folder without asking
                getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS)!!.resolve(name).writeText(text)
            }
        }.isSuccess
    }
}

/** Secrets, each encrypted with a key that never leaves the Android Keystore. */
private class Vault(context: Context) {
    private val kept = context.getSharedPreferences("vault", Context.MODE_PRIVATE)

    fun read(name: String): ByteArray? {
        val sealed = Base64.decode(kept.getString(name, null) ?: return null, Base64.NO_WRAP)
        val cipher = Cipher.getInstance(CIPHER)
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(TAG_BITS, sealed, 0, NONCE_BYTES))
        return cipher.doFinal(sealed, NONCE_BYTES, sealed.size - NONCE_BYTES)
    }

    fun write(name: String, secret: ByteArray) {
        val cipher = Cipher.getInstance(CIPHER)
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val sealed = cipher.iv + cipher.doFinal(secret)
        check(kept.edit().putString(name, Base64.encodeToString(sealed, Base64.NO_WRAP)).commit()) { "not saved" }
    }

    private fun key(): SecretKey {
        val store = KeyStore.getInstance(STORE).apply { load(null) }
        (store.getKey(KEY, null) as? SecretKey)?.let { return it }
        val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        val spec = KeyGenParameterSpec.Builder(KEY, purposes)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .build()
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE).apply { init(spec) }.generateKey()
    }

    private companion object {
        const val STORE = "AndroidKeyStore"
        const val CIPHER = "AES/GCM/NoPadding"
        const val KEY = "trebris-vault"
        const val NONCE_BYTES = 12
        const val TAG_BITS = 128
    }
}

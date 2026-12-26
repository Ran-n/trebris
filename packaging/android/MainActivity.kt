/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:31:37.300304
+ Revised: 	2026/12/26 23:46:04.595507
*/

package dev.dioxus.main

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageInstaller
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.MediaStore
import android.provider.Settings
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.addCallback
import androidx.activity.enableEdgeToEdge
import androidx.annotation.Keep
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import java.io.File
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
        // the page has a light and a dark of its own: some phones (Xiaomi's) would darken its light one in dark mode
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.decorView.isForceDarkAllowed = false
            webView.isForceDarkAllowed = false
        }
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

    override fun onResume() {
        super.onResume()
        UpdateInstaller.showWaiting(this)
    }

    /**
     * Hands the verified update at `path` to Android's installer; null once it has it, else why not. `allow` means
     * Android wants the person's permission first: its screen for that is open. Rust calls it by name
     * (crates/platform/updater/src/place/android.rs).
     */
    @Keep
    fun installApk(path: String): String? {
        if (!mayInstall()) return "allow"
        return UpdateInstaller(this).install(path)
    }

    /** Whether Android lets this app install one; when it doesn't, its screen for that is open. Rust calls it by name. */
    @Keep
    fun mayInstall(): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O || packageManager.canRequestPackageInstalls()) return true
        val screen = Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName"))
        startActivity(screen.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        return false
    }

    /**
     * What came of the update handed over last: null while the person decides, empty once installed, `cancelled` when
     * they declined, else why Android refused it. Rust calls it by name.
     */
    @Keep
    fun installAnswer(): String? = UpdateInstaller.answer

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

        /** Draws each bar's icons dark, for a light ground, or light. */
        @JavascriptInterface
        fun icons(status: Boolean, navigation: Boolean) {
            runOnUiThread {
                WindowCompat.getInsetsController(window, window.decorView).apply {
                    isAppearanceLightStatusBars = status
                    isAppearanceLightNavigationBars = navigation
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

/**
 * Installs an update through a PackageInstaller session, Android's way for an app to update itself. Android asks the
 * person on a screen of its own, which an app may open only while it is in front: one asked for meanwhile waits for
 * `onResume`. A newer update asked for while one still waits replaces it.
 */
class UpdateInstaller(private val activity: Activity) {
    /** Writes the APK at `path` into a session and commits it; null once committed, else why not. */
    fun install(path: String): String? {
        answer = null
        val apk = File(path)
        val installer = activity.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setAppPackageName(activity.packageName)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_REQUIRED)
        }
        val sessionId = try {
            installer.createSession(params)
        } catch (e: Exception) { // IOException, or SecurityException where Android refuses the app sessions
            Log.e(TAG, "no install session", e)
            return "could not start the install: ${e.message}"
        }
        val receiver = statusReceiver(sessionId)
        try {
            register(receiver, sessionId)
            installer.openSession(sessionId).use { session ->
                session.openWrite(ENTRY, 0, apk.length()).use { out ->
                    apk.inputStream().use { it.copyTo(out) }
                    session.fsync(out)
                }
                session.commit(statusSender(sessionId))
            }
        } catch (e: Exception) {
            unregister(activity.applicationContext, receiver)
            abandon(installer, sessionId)
            Log.e(TAG, "install session not written", e)
            return "could not hand the update to Android: ${e.message}"
        }
        Log.i(TAG, "install session committed: ${apk.length()} bytes")
        return null
    }

    private fun actionFor(sessionId: Int): String = "${activity.packageName}.INSTALL_STATUS.$sessionId"

    /** The receiver for the session's answers: the confirmation screen to open, or the result. */
    private fun statusReceiver(sessionId: Int): BroadcastReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                val confirm = confirmation(intent)
                if (confirm == null) {
                    Log.e(TAG, "install needs confirming but Android gave no screen for it")
                    answer = "Android gave no screen to confirm it"
                } else {
                    show(activity, Waiting(sessionId, this, confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)))
                }
                return
            }
            forget(sessionId)
            unregister(activity.applicationContext, this)
            val message = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE).orEmpty()
            when (status) {
                PackageInstaller.STATUS_SUCCESS -> {
                    Log.i(TAG, "update installed")
                    answer = ""
                }
                PackageInstaller.STATUS_FAILURE_ABORTED -> {
                    Log.i(TAG, "update install cancelled: $message")
                    answer = "cancelled"
                }
                else -> {
                    Log.e(TAG, "update install refused: status $status: $message")
                    answer = message.ifEmpty { "Android refused it ($status)" }
                }
            }
        }
    }

    private fun register(receiver: BroadcastReceiver, sessionId: Int) {
        ContextCompat.registerReceiver(
            activity.applicationContext,
            receiver,
            IntentFilter(actionFor(sessionId)),
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
    }

    /** Where Android answers the session: the receiver's action, sent through a PendingIntent. */
    private fun statusSender(sessionId: Int): android.content.IntentSender {
        val answer = Intent(actionFor(sessionId)).setPackage(activity.packageName)
        val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
        return PendingIntent.getBroadcast(activity, sessionId, answer, flags or PendingIntent.FLAG_UPDATE_CURRENT)
            .intentSender
    }

    private fun confirmation(intent: Intent): Intent? =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
        } else {
            @Suppress("DEPRECATION")
            intent.getParcelableExtra(Intent.EXTRA_INTENT)
        }

    companion object {
        private const val TAG = "trebris.update"
        private const val ENTRY = "update.apk"

        /** What `installAnswer` tells. Written on the main thread and the installing one, read by Rust's. */
        @Volatile var answer: String? = null
            private set

        /** A confirmation asked for while the app wasn't in front, with the session and receiver it belongs to. */
        private class Waiting(val sessionId: Int, val receiver: BroadcastReceiver, val confirm: Intent)

        /** The newest waiting confirmation. Touched only on the main thread: receivers and onResume run there. */
        private var waiting: Waiting? = null

        /** Opens the confirmation now if the app is in front, else when it next is; it replaces a waiting one. */
        private fun show(activity: Activity, next: Waiting) {
            waiting?.let { supersede(activity, it) }
            val inFront = (activity as? LifecycleOwner)?.lifecycle?.currentState?.isAtLeast(Lifecycle.State.RESUMED)
            if (inFront == true) {
                activity.startActivity(next.confirm)
            } else {
                Log.i(TAG, "install confirmation waits for the app to be in front")
                waiting = next
            }
        }

        /** Gives up a waiting confirmation that a newer install replaces: its session abandoned, its receiver freed. */
        private fun supersede(activity: Activity, older: Waiting) {
            Log.i(TAG, "a newer install replaces the one waiting for its confirmation")
            waiting = null
            unregister(activity.applicationContext, older.receiver)
            abandon(activity.packageManager.packageInstaller, older.sessionId)
        }

        /** Drops the waiting confirmation of a session that has ended, if it is the one waiting. */
        private fun forget(sessionId: Int) {
            if (waiting?.sessionId == sessionId) {
                waiting = null
            }
        }

        private fun unregister(context: Context, receiver: BroadcastReceiver) {
            try {
                context.unregisterReceiver(receiver)
            } catch (e: IllegalArgumentException) {
                Log.e(TAG, "install status receiver not released", e)
            }
        }

        private fun abandon(installer: PackageInstaller, sessionId: Int) {
            try {
                installer.abandonSession(sessionId)
            } catch (e: Exception) {
                Log.e(TAG, "install session $sessionId not abandoned", e)
            }
        }

        /** Opens a confirmation that waited for the app to come to the front. */
        fun showWaiting(activity: Activity) {
            val next = waiting ?: return
            waiting = null
            Log.i(TAG, "opening the install confirmation that waited")
            activity.startActivity(next.confirm)
        }
    }
}

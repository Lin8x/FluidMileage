package io.github.lin8x.fluidmileage.fmnative

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.util.Base64
import android.view.View
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.ActivityResult
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONArray
import java.io.File
import java.security.MessageDigest

@InvokeArg class PathArgs { lateinit var path: String }
@InvokeArg class ValueArgs { lateinit var value: String }
@InvokeArg class BarsArgs { var dark: Boolean = false }
@InvokeArg class DoneArgs { var upTo: Long = 0 }
@InvokeArg class FileArgs { var name: String = "export"; var mime: String = "application/octet-stream"; var data: String = "" }
@InvokeArg class RemindArgs { var at: LongArray = longArrayOf(); var title: String = ""; var text: String = ""; var daily: Boolean = false }

/** What the app needs from the phone. Called from Rust only (see apps/desktop/src-tauri/src/phone.rs). */
@TauriPlugin(permissions = [
    Permission(strings = [Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION], alias = "location"),
    Permission(strings = ["android.permission.ACCESS_BACKGROUND_LOCATION"], alias = "always"),
    Permission(strings = ["android.permission.POST_NOTIFICATIONS"], alias = "notify"),
])
class NativePlugin(private val activity: Activity) : Plugin(activity) {
    private val lm by lazy { activity.getSystemService(Context.LOCATION_SERVICE) as LocationManager }
    private val none get() = JSObject()

    override fun load(webView: WebView) {
        activity.runOnUiThread {
            // Text size is applied by the page itself, so boxes grow with the words.
            webView.settings.textZoom = 100
            // Android 15 draws apps behind the system bars. Keep clear of them, of camera holes and of the keyboard.
            val root = activity.findViewById<View>(android.R.id.content)
            ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
                val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
                v.setPadding(b.left, b.top, b.right, b.bottom)
                WindowInsetsCompat.CONSUMED
            }
            ViewCompat.requestApplyInsets(root)
            // Back closes what is open first. On the first page it puts the app away.
            (activity as? ComponentActivity)?.onBackPressedDispatcher?.addCallback(object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() = webView.evaluateJavascript("window.fmBack?.() === true") { if (it != "true") activity.moveTaskToBack(true) }
            })
        }
    }
    /** Light or dark, to match the page. */
    @Command
    fun bars(invoke: Invoke) {
        val dark = invoke.parseArgs(BarsArgs::class.java).dark
        activity.runOnUiThread {
            activity.findViewById<View>(android.R.id.content).setBackgroundColor(if (dark) 0xFF14171A.toInt() else 0xFFFFFFFF.toInt())
            WindowCompat.getInsetsController(activity.window, activity.window.decorView).run { isAppearanceLightStatusBars = !dark; isAppearanceLightNavigationBars = !dark }
        }
        invoke.resolve(none)
    }
    @Command
    fun textScale(invoke: Invoke) = invoke.resolve(JSObject().put("value", activity.resources.configuration.fontScale.toString()))

    // ---- the database key ----
    @Command
    fun keyGet(invoke: Invoke) = invoke.resolve(JSObject().put("value", Vault.get(activity, "db") ?: ""))
    @Command
    fun keyPut(invoke: Invoke) { Vault.put(activity, "db", invoke.parseArgs(ValueArgs::class.java).value); invoke.resolve(none) }

    // ---- finding drives ----
    @Command
    fun trackAccess(invoke: Invoke) {
        val power = activity.getSystemService(Context.POWER_SERVICE) as PowerManager
        invoke.resolve(JSObject().put("fine", TrackService.fine(activity)).put("always", TrackService.always(activity)).put("gps", TrackService.on(lm)).put("on", TrackService.wanted(activity))
            .put("notify", (activity.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager).areNotificationsEnabled()).put("battery", power.isIgnoringBatteryOptimizations(activity.packageName)))
    }
    @Command
    fun trackStart(invoke: Invoke) { TrackService.want(activity, true); TrackService.start(activity, true); invoke.resolve(none) }
    @Command
    fun trackStop(invoke: Invoke) { TrackService.want(activity, false); TrackService.stop(activity); invoke.resolve(none) }
    @Command
    fun trackPoints(invoke: Invoke) = invoke.resolve(JSObject().put("points", Points.all(activity)))
    @Command
    fun trackDone(invoke: Invoke) { Points.done(activity, invoke.parseArgs(DoneArgs::class.java).upTo); invoke.resolve(none) }

    /** Asks for location, then notifications, then location all the time. Android wants them one by one. */
    @Command
    fun trackAsk(invoke: Invoke) {
        if (!TrackService.on(lm)) { startActivityForResult(invoke, Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS), "gpsDone"); return }
        askFine(invoke)
    }
    @ActivityCallback
    fun gpsDone(invoke: Invoke, r: ActivityResult) = askFine(invoke)
    private var asked = false
    private fun askFine(invoke: Invoke) {
        if (TrackService.fine(activity)) askNotify(invoke)
        else if (asked && !activity.shouldShowRequestPermissionRationale(Manifest.permission.ACCESS_FINE_LOCATION)) openSettings(invoke) // Android will not ask again
        else { asked = true; requestPermissionForAlias("location", invoke, "fineDone") }
    }
    @PermissionCallback
    fun fineDone(invoke: Invoke) = if (TrackService.fine(activity)) askNotify(invoke) else invoke.resolve(none)
    private fun askNotify(invoke: Invoke) {
        if (Build.VERSION.SDK_INT >= 33 && activity.checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) requestPermissionForAlias("notify", invoke, "notifyDone")
        else askAlways(invoke)
    }
    @PermissionCallback
    fun notifyDone(invoke: Invoke) = askAlways(invoke)
    private var askedAlways = false
    private fun askAlways(invoke: Invoke) {
        if (TrackService.always(activity)) { invoke.resolve(none); return }
        if (askedAlways && !activity.shouldShowRequestPermissionRationale("android.permission.ACCESS_BACKGROUND_LOCATION")) { openSettings(invoke); return }
        askedAlways = true
        requestPermissionForAlias("always", invoke, "alwaysDone")
    }
    @PermissionCallback
    fun alwaysDone(invoke: Invoke) = invoke.resolve(none)
    private fun openSettings(invoke: Invoke) = startActivityForResult(invoke, Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:" + activity.packageName)), "settingsDone")
    @ActivityCallback
    fun settingsDone(invoke: Invoke, r: ActivityResult) = invoke.resolve(none)

    @SuppressLint("BatteryLife") // a drive log that stops working halfway is useless, and GPS is only on while driving
    @Command
    fun batteryAsk(invoke: Invoke) = startActivityForResult(invoke, Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:" + activity.packageName)), "settingsDone")

    /** One good fix, for "Use where I am now". Answers "blocked", "off" or "slow" when there is none. */
    @Command
    fun whereAmI(invoke: Invoke) { if (TrackService.fine(activity)) fix(invoke) else requestPermissionForAlias("location", invoke, "whereDone") }
    @PermissionCallback
    fun whereDone(invoke: Invoke) = if (TrackService.fine(activity)) fix(invoke) else invoke.resolve(JSObject().put("why", "blocked"))
    @SuppressLint("MissingPermission")
    private fun fix(invoke: Invoke) {
        if (!TrackService.on(lm)) { invoke.resolve(JSObject().put("why", "off")); return }
        val from = listOf(LocationManager.GPS_PROVIDER, LocationManager.NETWORK_PROVIDER, "fused").filter { lm.allProviders.contains(it) }
        var best: Location? = from.mapNotNull { lm.getLastKnownLocation(it) }.filter { System.currentTimeMillis() - it.time < 60_000 }.minByOrNull { it.accuracy }
        val ui = Handler(Looper.getMainLooper())
        var over = false
        lateinit var ear: LocationListener
        val end = Runnable {
            if (over) return@Runnable
            over = true
            lm.removeUpdates(ear)
            val l = best
            invoke.resolve(if (l == null) JSObject().put("why", "slow") else JSObject().put("lat", l.latitude).put("lng", l.longitude).put("acc", l.accuracy.toDouble()))
        }
        ear = object : LocationListener {
            override fun onLocationChanged(l: Location) { if (best == null || l.accuracy < best!!.accuracy) best = l; if (l.accuracy <= 30) end.run() else ui.postDelayed(end, 5000) }
            override fun onProviderEnabled(p: String) {}
            override fun onProviderDisabled(p: String) {}
            @Deprecated("Needed by phones before Android 10") override fun onStatusChanged(p: String?, s: Int, e: Bundle?) {}
        }
        if (best != null && best!!.accuracy <= 50) { end.run(); return }
        from.forEach { try { lm.requestLocationUpdates(it, 1000, 0f, ear, Looper.getMainLooper()) } catch (_: Exception) {} }
        ui.postDelayed(end, 18_000)
    }

    // ---- reminders ----
    @Command
    fun notifyAsk(invoke: Invoke) = if (Build.VERSION.SDK_INT >= 33) requestPermissionForAlias("notify", invoke, "alwaysDone") else invoke.resolve(none)
    @Command
    fun remindAt(invoke: Invoke) {
        val a = invoke.parseArgs(RemindArgs::class.java)
        Remind.set(activity, JSONArray(a.at.toList()), a.title, a.text, a.daily)
        invoke.resolve(none)
    }

    // ---- files ----
    private var waiting = FileArgs()
    private fun safe(n: String) = n.replace(Regex("[\\\\/:*?\"<>|\\p{Cntrl}]+"), " ").trim().ifEmpty { "export" }
    @Command
    fun saveFile(invoke: Invoke) {
        waiting = invoke.parseArgs(FileArgs::class.java)
        startActivityForResult(invoke, Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(waiting.mime).putExtra(Intent.EXTRA_TITLE, safe(waiting.name)), "saveDone")
    }
    @ActivityCallback
    fun saveDone(invoke: Invoke, r: ActivityResult) {
        val uri = r.data?.data
        if (r.resultCode != Activity.RESULT_OK || uri == null) { invoke.resolve(JSObject().put("ok", false)); return }
        try {
            activity.contentResolver.openOutputStream(uri, "wt")!!.use { it.write(Base64.decode(waiting.data, Base64.DEFAULT)) }
            invoke.resolve(JSObject().put("ok", true))
        } catch (e: Exception) { invoke.reject(e.message ?: "") } finally { waiting = FileArgs() }
    }
    @Command
    fun shareFile(invoke: Invoke) {
        val a = invoke.parseArgs(FileArgs::class.java)
        try {
            val dir = File(activity.cacheDir, "shared").apply { deleteRecursively(); mkdirs() }
            val f = File(dir, safe(a.name)).apply { writeBytes(Base64.decode(a.data, Base64.DEFAULT)) }
            val uri = FileProvider.getUriForFile(activity, activity.packageName + ".fmupdates", f)
            val send = Intent(Intent.ACTION_SEND).setType(a.mime).putExtra(Intent.EXTRA_STREAM, uri).putExtra(Intent.EXTRA_SUBJECT, a.name.substringBeforeLast('.')).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            send.clipData = android.content.ClipData.newRawUri("", uri)
            activity.startActivity(Intent.createChooser(send, null))
            invoke.resolve(JSObject().put("ok", true))
        } catch (e: Exception) { invoke.reject(e.message ?: "") }
    }

    // ---- updates ----
    /** Which store installed us: decides how updates are applied. */
    @Command
    fun installSource(invoke: Invoke) {
        val pm = activity.packageManager
        val from = try {
            if (Build.VERSION.SDK_INT >= 30) pm.getInstallSourceInfo(activity.packageName).installingPackageName else @Suppress("DEPRECATION") pm.getInstallerPackageName(activity.packageName)
        } catch (e: Exception) { null }
        invoke.resolve(JSObject().put("value", from ?: ""))
    }
    /** Hands an update that was already checked to Android's installer. */
    @Command
    fun installApk(invoke: Invoke) {
        val path = invoke.parseArgs(PathArgs::class.java).path
        if (!activity.packageManager.canRequestPackageInstalls()) {
            activity.startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + activity.packageName)))
            invoke.reject("Allow FluidMileage to install updates, then tap Update now again.")
            return
        }
        val uri = FileProvider.getUriForFile(activity, activity.packageName + ".fmupdates", File(path))
        activity.startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(uri, "application/vnd.android.package-archive").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK))
        invoke.resolve(none)
    }
    /** SHA-256 of our own signing certificate, compared with the official one. */
    @Command
    fun appCertSha256(invoke: Invoke) {
        val pm = activity.packageManager
        val sigs = if (Build.VERSION.SDK_INT >= 28) pm.getPackageInfo(activity.packageName, PackageManager.GET_SIGNING_CERTIFICATES).signingInfo?.apkContentsSigners
            else @Suppress("DEPRECATION") pm.getPackageInfo(activity.packageName, PackageManager.GET_SIGNATURES).signatures
        val cert = sigs?.firstOrNull()?.toByteArray()
        invoke.resolve(JSObject().put("value", cert?.let { MessageDigest.getInstance("SHA-256").digest(it).joinToString(":") { b -> "%02X".format(b) } } ?: ""))
    }
}

package io.github.lin8x.fluidmileage.fmnative

import android.Manifest
import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.hardware.Sensor
import android.hardware.SensorManager
import android.hardware.TriggerEvent
import android.hardware.TriggerEventListener
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat

/**
 * Saves location points while the person drives, also when the app is closed. It decides nothing about
 * drives; `crates/core/src/track.rs` does that later.
 *
 * To be easy on the battery it waits with GPS off. The phone's motion sensor, or a move seen by cell towers
 * and Wi-Fi, wakes it up. Then GPS looks for a moment, and stays on only if the phone is moving like a car.
 */
class TrackService : Service(), LocationListener {
    private enum class Mode { WAIT, LOOK, DRIVE }

    private val lm by lazy { getSystemService(LOCATION_SERVICE) as LocationManager }
    private val sensors by lazy { getSystemService(SENSOR_SERVICE) as SensorManager }
    private val motion by lazy { sensors.getDefaultSensor(Sensor.TYPE_SIGNIFICANT_MOTION) }
    private val ui = Handler(Looper.getMainLooper())
    private val wake by lazy { (getSystemService(POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "fluidmileage:drive").apply { setReferenceCounted(false) } }
    private var mode = Mode.WAIT
    private var rest: Location? = null // where the phone is parked
    private var moved: Location? = null // the last spot that was clearly somewhere else
    private var nap = 0L // no looking before this time, after looking and finding nothing

    private val onMotion = object : TriggerEventListener() { override fun onTrigger(e: TriggerEvent?) { look() } }
    private val lookOver = Runnable { if (mode == Mode.LOOK) { nap = System.currentTimeMillis() + NAP; waitForMove() } }
    private val stillOver = object : Runnable {
        override fun run() {
            val m = moved ?: return waitForMove()
            val left = m.time + STILL - System.currentTimeMillis()
            if (left <= 0) waitForMove() else ui.postDelayed(this, left + 1000)
        }
    }
    private val gpsSwitch = object : BroadcastReceiver() { override fun onReceive(c: Context?, i: Intent?) { show(); if (mode == Mode.WAIT) waitForMove() } }

    override fun onBind(i: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        ContextCompat.registerReceiver(this, gpsSwitch, IntentFilter(LocationManager.PROVIDERS_CHANGED_ACTION), ContextCompat.RECEIVER_NOT_EXPORTED)
    }

    override fun onStartCommand(i: Intent?, flags: Int, id: Int): Int {
        try {
            ServiceCompat.startForeground(this, ID, note(), if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION else 0)
        } catch (e: Exception) { // the permission was taken away, or Android does not allow starting right now
            stopSelf()
            return START_NOT_STICKY
        }
        if (!fine(this)) { stopSelf(); return START_NOT_STICKY }
        // Opening the app counts as a reason to check, so a drive that began unseen is picked up.
        if (mode == Mode.WAIT) { waitForMove(); if (i?.getBooleanExtra("look", false) == true) look() }
        return START_STICKY
    }

    override fun onDestroy() {
        ui.removeCallbacksAndMessages(null)
        lm.removeUpdates(this)
        motion?.let { sensors.cancelTriggerSensor(onMotion, it) }
        if (wake.isHeld) wake.release()
        unregisterReceiver(gpsSwitch)
        super.onDestroy()
    }

    // ---- the three modes ----
    @SuppressLint("MissingPermission")
    private fun waitForMove() {
        mode = Mode.WAIT
        ui.removeCallbacksAndMessages(null)
        moved?.let { rest = it }
        moved = null
        if (wake.isHeld) wake.release()
        listen(quiet(), 60_000, 60f)
        motion?.let { sensors.cancelTriggerSensor(onMotion, it); sensors.requestTriggerSensor(onMotion, it) }
        show()
    }
    private fun look() {
        if (mode != Mode.WAIT) return
        val left = nap - System.currentTimeMillis()
        if (left > 0) { ui.postDelayed({ waitForMove(); look() }, left); return } // walking around: try again a bit later
        mode = Mode.LOOK
        wake.acquire(LOOK + 5000)
        listen(listOf(LocationManager.GPS_PROVIDER), 3000, 0f)
        ui.postDelayed(lookOver, LOOK)
        show()
    }
    private fun drive(l: Location) {
        mode = Mode.DRIVE
        ui.removeCallbacksAndMessages(null)
        // The parked spot goes first, so the drive starts there and not where GPS woke up.
        rest?.let { Points.add(this, maxOf(it.time, l.time - 120_000), it.latitude, it.longitude, minOf(it.accuracy, 70f), 0f) }
        moved = l
        wake.acquire(12 * 3_600_000L)
        listen(listOf(LocationManager.GPS_PROVIDER), 5000, 0f)
        ui.postDelayed(stillOver, STILL)
        getSharedPreferences("fm.track", MODE_PRIVATE).edit().putLong("drove", System.currentTimeMillis()).apply()
        show()
    }

    override fun onLocationChanged(l: Location) {
        when (mode) {
            Mode.WAIT -> {
                val r = rest
                val far = r != null && l.distanceTo(r) > 200 + l.accuracy + r.accuracy
                if (far || l.hasSpeed() && l.speed > CAR) look() else if (r == null || l.accuracy <= r.accuracy || l.time - r.time > 600_000) rest = l
            }
            Mode.LOOK -> if (l.accuracy <= 50 && (l.speed > CAR || (rest?.let { l.distanceTo(it) > 400 && l.speed > 3 } == true))) { drive(l); save(l) }
            Mode.DRIVE -> {
                if (l.accuracy <= 75) save(l)
                val m = moved
                if (m == null || l.distanceTo(m) > 60 + l.accuracy / 2) moved = l
            }
        }
    }
    private fun save(l: Location) = Points.add(this, l.time, l.latitude, l.longitude, if (l.hasAccuracy()) l.accuracy else 50f, if (l.hasSpeed()) l.speed else 0f)

    /** Sources that do not turn GPS on. */
    private fun quiet() = if (Build.VERSION.SDK_INT >= 31 && lm.hasProvider(LocationManager.FUSED_PROVIDER)) listOf(LocationManager.FUSED_PROVIDER) else listOf(LocationManager.NETWORK_PROVIDER, LocationManager.PASSIVE_PROVIDER)
    @SuppressLint("MissingPermission")
    private fun listen(from: List<String>, every: Long, meters: Float) {
        lm.removeUpdates(this)
        for (p in from) try {
            if (Build.VERSION.SDK_INT >= 31) {
                val q = if (p == LocationManager.GPS_PROVIDER) android.location.LocationRequest.QUALITY_HIGH_ACCURACY else android.location.LocationRequest.QUALITY_LOW_POWER
                lm.requestLocationUpdates(p, android.location.LocationRequest.Builder(every).setQuality(q).setMinUpdateIntervalMillis(every / 2).setMinUpdateDistanceMeters(meters).build(), mainExecutor, this)
            } else lm.requestLocationUpdates(p, every, meters, this, Looper.getMainLooper())
        } catch (_: Exception) { /* this phone does not have this source */ }
    }
    override fun onProviderEnabled(p: String) {}
    override fun onProviderDisabled(p: String) {}
    @Deprecated("Needed by phones before Android 10") override fun onStatusChanged(p: String?, s: Int, e: Bundle?) {}

    // ---- the sign Android asks for while this runs ----
    private fun note(): Notification {
        channel(this, TRACK, R.string.fm_channel_track, NotificationManager.IMPORTANCE_LOW)
        val text = if (!on(lm)) R.string.fm_no_gps else when (mode) { Mode.DRIVE -> R.string.fm_driving; Mode.LOOK -> R.string.fm_looking; Mode.WAIT -> R.string.fm_ready }
        return NotificationCompat.Builder(this, TRACK).setSmallIcon(icon(this)).setContentTitle(getString(text)).setOngoing(true).setShowWhen(false).setSilent(true)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_DEFERRED).setContentIntent(opener(this)).build()
    }
    private fun show() { (getSystemService(NOTIFICATION_SERVICE) as NotificationManager).notify(ID, note()) }

    companion object {
        private const val ID = 1
        private const val TRACK = "track"
        private const val CAR = 5.5f // meters a second, about 12 mph
        private const val LOOK = 90_000L
        private const val NAP = 120_000L
        private const val STILL = 6 * 60_000L // a bit longer than the core needs to end a drive

        fun fine(c: Context) = ContextCompat.checkSelfPermission(c, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED
        fun always(c: Context) = fine(c) && (Build.VERSION.SDK_INT < 29 || ContextCompat.checkSelfPermission(c, Manifest.permission.ACCESS_BACKGROUND_LOCATION) == PackageManager.PERMISSION_GRANTED)
        fun on(lm: LocationManager) = if (Build.VERSION.SDK_INT >= 28) lm.isLocationEnabled else lm.isProviderEnabled(LocationManager.GPS_PROVIDER)
        fun wanted(c: Context) = c.getSharedPreferences("fm.track", MODE_PRIVATE).getBoolean("on", false)
        fun want(c: Context, on: Boolean) = c.getSharedPreferences("fm.track", MODE_PRIVATE).edit().putBoolean("on", on).apply()
        fun droveToday(c: Context) = android.text.format.DateUtils.isToday(c.getSharedPreferences("fm.track", MODE_PRIVATE).getLong("drove", 0))
        fun start(c: Context, look: Boolean = false) {
            if (wanted(c) && fine(c)) try { ContextCompat.startForegroundService(c, Intent(c, TrackService::class.java).putExtra("look", look)) } catch (_: Exception) { /* not allowed from the background right now */ }
        }
        fun stop(c: Context) { c.stopService(Intent(c, TrackService::class.java)) }
        fun icon(c: Context) = c.resources.getIdentifier("ic_stat_dial", "drawable", c.packageName).takeIf { it != 0 } ?: android.R.drawable.ic_menu_mylocation
        fun opener(c: Context): PendingIntent? = c.packageManager.getLaunchIntentForPackage(c.packageName)?.let { PendingIntent.getActivity(c, 0, it, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT) }
        fun channel(c: Context, id: String, name: Int, level: Int) { (c.getSystemService(NOTIFICATION_SERVICE) as NotificationManager).createNotificationChannel(NotificationChannel(id, c.getString(name), level)) }
    }
}

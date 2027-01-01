package io.github.lin8x.fluidmileage.fmnative

import android.app.AlarmManager
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat
import org.json.JSONArray

/** The main reminder. The app hands over the next few times, so it also rings when the app stays closed. */
object Remind {
    private fun prefs(c: Context) = c.getSharedPreferences("fm.remind", Context.MODE_PRIVATE)
    fun set(c: Context, at: JSONArray, title: String, text: String, daily: Boolean) {
        prefs(c).edit().putString("at", at.toString()).putString("title", title).putString("text", text).putBoolean("daily", daily).apply()
        arm(c)
    }
    fun arm(c: Context) {
        val l = JSONArray(prefs(c).getString("at", "[]"))
        val next = (0 until l.length()).map { l.getLong(it) }.filter { it > System.currentTimeMillis() }.minOrNull()
        val am = c.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val go = PendingIntent.getBroadcast(c, 0, Intent(c, RemindReceiver::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        if (next == null) am.cancel(go) else am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, next, go)
    }
    fun ring(c: Context) {
        val p = prefs(c)
        if (!p.getBoolean("daily", false) || TrackService.droveToday(c)) {
            TrackService.channel(c, "remind", R.string.fm_channel_remind, NotificationManager.IMPORTANCE_DEFAULT)
            val n = NotificationCompat.Builder(c, "remind").setSmallIcon(TrackService.icon(c)).setContentTitle(p.getString("title", "")).setContentText(p.getString("text", ""))
                .setAutoCancel(true).setContentIntent(TrackService.opener(c)).build()
            (c.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager).notify(2, n)
        }
        arm(c)
    }
}
class RemindReceiver : BroadcastReceiver() { override fun onReceive(c: Context, i: Intent) = Remind.ring(c) }

/** After a restart or an update, carry on. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        if (i.action != Intent.ACTION_BOOT_COMPLETED && i.action != Intent.ACTION_MY_PACKAGE_REPLACED) return
        Remind.arm(c)
        if (TrackService.always(c)) TrackService.start(c)
    }
}

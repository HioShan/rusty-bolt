package io.github.hioshan.rustybolt

import android.app.*
import android.content.*
import android.os.Build
import java.util.Calendar

// Одно местное напоминание. Будильник ставим заново каждый день,
// чтобы при смене часового пояса осталось выбранное время.
class Reminder : BroadcastReceiver() {
  companion object {
    private const val CHANNEL = "study"
    private const val SHOW = "io.github.hioshan.rustybolt.STUDY"
    private const val ID = 731

    private fun prefs(context: Context) =
      context.getSharedPreferences("study-reminder", Context.MODE_PRIVATE)

    fun minute(context: Context) = prefs(context).getInt("minute", -1)

    fun language(context: Context, english: Boolean) {
      prefs(context).edit().putBoolean("english", english).apply()
    }

    fun allowed(context: Context): Boolean {
      val manager = context.getSystemService(NotificationManager::class.java)
      if (!manager.areNotificationsEnabled()) return false
      return Build.VERSION.SDK_INT < 26 ||
        manager.getNotificationChannel(CHANNEL)?.importance != NotificationManager.IMPORTANCE_NONE
    }

    fun set(context: Context, value: Int) {
      if (value !in -1..1439) return
      prefs(context).edit().putInt("minute", value).apply()
      val alarm = context.getSystemService(AlarmManager::class.java)
      val intent = Intent(context, Reminder::class.java).setAction(SHOW)
      val event = PendingIntent.getBroadcast(context, ID, intent, PendingIntent.FLAG_IMMUTABLE)
      alarm.cancel(event)
      if (value == -1) {
        context.getSystemService(NotificationManager::class.java).cancel(ID)
        return
      }
      val now = System.currentTimeMillis()
      val next = Calendar.getInstance().apply {
        set(Calendar.HOUR_OF_DAY, value / 60)
        set(Calendar.MINUTE, value % 60)
        set(Calendar.SECOND, 0)
        set(Calendar.MILLISECOND, 0)
        if (timeInMillis <= now) add(Calendar.DAY_OF_YEAR, 1)
      }
      // Точный будильник не нужен. Android может немного отложить уведомление.
      alarm.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, next.timeInMillis, event)
    }
  }

  override fun onReceive(context: Context, intent: Intent) {
    val value = minute(context)
    if (value < 0) return
    set(context, value)
    if (intent.action != SHOW || !allowed(context)) return
    val english = prefs(context).getBoolean("english", false)
    val manager = context.getSystemService(NotificationManager::class.java)
    if (Build.VERSION.SDK_INT >= 26) {
      manager.createNotificationChannel(NotificationChannel(CHANNEL,
        if (english) "Study reminders" else "Напоминания об учёбе", NotificationManager.IMPORTANCE_DEFAULT))
    }
    val open = PendingIntent.getActivity(context, ID, Intent(context, MainActivity::class.java)
      .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP), PendingIntent.FLAG_IMMUTABLE)
    val message = androidx.core.app.NotificationCompat.Builder(context, CHANNEL)
      .setSmallIcon(R.drawable.ic_reminder)
      .setContentTitle("Rusty Bolt")
      .setContentText(if (english) "Ready for a little Rust practice?" else "Потренируемся немного на Rust?")
      .setContentIntent(open).setAutoCancel(true).build()
    try { manager.notify(ID, message) } catch (_: SecurityException) {
      // Разрешение могли отозвать во время отправки.
    }
  }
}

package io.github.hioshan.rustybolt

import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

// Главное окно приложения на Android. Почти всю работу здесь делает Tauri.
//
// Свой код нужен для вещей, которые страница не может узнать или сделать сама:
//  1. сколько места по краям экрана занято системой: полоса состояния сверху,
//     кнопки навигации снизу, вырез камеры и клавиатура телефона, когда она открыта;
//  2. перекрасить значки в системных полосах, когда в приложении меняется тема;
//  3. запросить доступ к домашней сети для синхронизации на Android 17 и новее,
//  4. напомнить об уроке и открыть системный выбор файла прогресса.
//
// Страница общается с этим кодом через объект window.RustyBoltSystem.
// Вторая половина разговора написана в src/app.html и src/lib/settings.svelte.ts.
class MainActivity : TauriActivity() {
  // Пять чисел через запятую в единицах страницы: отступы сверху, справа, снизу
  // и слева, а пятое — высота клавиатуры телефона (ноль, когда она закрыта).
  // @Volatile: это значение пишет один поток программы, а читает другой.
  @Volatile
  private var insets = "0,0,0,0,0"

  override fun onCreate(savedInstanceState: Bundle?) {
    // Приложение рисуется на весь экран, в том числе под системными полосами.
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  // Tauri вызывает эту функцию, когда создал окно со страницей, но ещё ничего в него не загрузил.
  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Bridge(webView), "RustyBoltSystem")

    // Система сообщает о своих полосах при запуске и при каждой перемене:
    // повернули экран, открыли или закрыли клавиатуру телефона.
    ViewCompat.setOnApplyWindowInsetsListener(webView) { view, windowInsets ->
      val bars = windowInsets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val keyboard = windowInsets.getInsets(WindowInsetsCompat.Type.ime())
      // Система считает в точках экрана, страница — в своих единицах. density переводит одно в другое.
      val density = resources.displayMetrics.density
      insets = listOf(bars.top, bars.right, bars.bottom, bars.left, keyboard.bottom)
        .joinToString(",") { (it / density).toString() }
      // Если страница уже загружена, она сразу подвинет свои края.
      webView.evaluateJavascript("window.rustyBoltInsets && window.rustyBoltInsets('$insets')", null)
      ViewCompat.onApplyWindowInsets(view, windowInsets)
    }
  }

  // То, что страница может вызвать из своего кода.
  inner class Bridge(private val webView: WebView) {
    private val networkPermission = "android.permission.ACCESS_LOCAL_NETWORK"

    @JavascriptInterface
    fun networkAllowed(): Boolean =
      Build.VERSION.SDK_INT < 37 ||
        checkSelfPermission(networkPermission) == PackageManager.PERMISSION_GRANTED

    // Вызывается только кнопкой на странице синхронизации.
    @JavascriptInterface
    fun requestNetwork() {
      runOnUiThread {
        requestPermissions(arrayOf(networkPermission)) {
          webView.evaluateJavascript("window.dispatchEvent(new Event('rusty-network'))", null)
        }
      }
    }


    @JavascriptInterface
    fun reminderMinute(): Int = Reminder.minute(applicationContext)

    @JavascriptInterface
    fun notificationsAllowed(): Boolean = Reminder.allowed(applicationContext)

    @JavascriptInterface
    fun reminderLanguage(english: Boolean) = Reminder.language(applicationContext, english)

    @JavascriptInterface
    fun setReminder(minute: Int) {
      runOnUiThread {
        fun applyTime() {
          if (minute == -1 || notificationsAllowed()) Reminder.set(applicationContext, minute)
          webView.evaluateJavascript("window.dispatchEvent(new Event('rusty-reminder'))", null)
        }
        if (minute >= 0 && Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) {
          requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS")) { applyTime() }
        } else applyTime()
      }
    }

    private fun fileResult(status: String, data: String = "") {
      val detail = org.json.JSONObject().put("status", status).put("data", data)
      webView.post {
        webView.evaluateJavascript("window.dispatchEvent(new CustomEvent('rusty-file',{detail:$detail}))", null)
      }
    }

    // Пользователь сам выбирает документ. Доступ ко всему хранилищу не нужен.
    @JavascriptInterface
    fun progressFile(code: String) {
      val save = code.isNotEmpty()
      val intent = Intent(if (save) Intent.ACTION_CREATE_DOCUMENT else Intent.ACTION_OPEN_DOCUMENT)
        .addCategory(Intent.CATEGORY_OPENABLE)
        .setType(if (save) "application/json" else "*/*")
      if (save) intent.putExtra(Intent.EXTRA_TITLE, "rusty-bolt-progress.json")
      runOnUiThread {
        try {
          launchActivityForResult(intent) { result ->
            val uri = result?.data?.data
            if (result?.resultCode != RESULT_OK || uri == null) {
              fileResult("cancel")
            } else {
              Thread {
                try {
                  if (save) {
                    requireNotNull(contentResolver.openOutputStream(uri, "wt")).use {
                      it.write(code.toByteArray())
                    }
                    fileResult("saved")
                  } else {
                    val bytes = java.io.ByteArrayOutputStream()
                    requireNotNull(contentResolver.openInputStream(uri)).use { input ->
                      val buffer = ByteArray(8192)
                      while (true) {
                        val count = input.read(buffer)
                        if (count < 0) break
                        require(bytes.size() + count <= 2097152)
                        bytes.write(buffer, 0, count)
                      }
                    }
                    fileResult("read", bytes.toString("UTF-8"))
                  }
                } catch (_: Exception) { fileResult("error") }
              }.start()
            }
          }
        } catch (_: Exception) { fileResult("error") }
      }
    }

    /** Отступы на эту минуту. Страница спрашивает их при запуске. */
    @JavascriptInterface
    fun insets(): String = insets

    /** Страница сообщает свою тему. В тёмной теме значки в системных полосах должны быть светлыми. */
    @JavascriptInterface
    fun setDarkTheme(dark: Boolean) {
      runOnUiThread {
        val bars = WindowCompat.getInsetsController(window, window.decorView)
        bars.isAppearanceLightStatusBars = !dark
        bars.isAppearanceLightNavigationBars = !dark
      }
    }
  }
}

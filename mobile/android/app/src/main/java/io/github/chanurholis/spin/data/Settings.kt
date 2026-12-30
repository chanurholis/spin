package io.github.chanurholis.spin.data

import android.content.Context
import android.content.SharedPreferences
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import uniffi.spin_core.CoreException
import uniffi.spin_core.SpinCore
import java.util.Locale
import kotlin.reflect.KProperty

enum class Look { System, Dark, Light }

/** The app's settings: read by the screens as they change, and kept as they're set. */
class Settings(context: Context) {
    private val saved: SharedPreferences = context.getSharedPreferences("settings", Context.MODE_PRIVATE)

    private inner class Flag(private val key: String, default: Boolean) {
        private var now by mutableStateOf(saved.getBoolean(key, default))

        operator fun getValue(owner: Any?, property: KProperty<*>) = now
        operator fun setValue(owner: Any?, property: KProperty<*>, value: Boolean) {
            now = value
            saved.edit { putBoolean(key, value) }
        }
    }

    private inner class Text(private val key: String, default: String) {
        private var now by mutableStateOf(saved.getString(key, null) ?: default)

        operator fun getValue(owner: Any?, property: KProperty<*>) = now
        operator fun setValue(owner: Any?, property: KProperty<*>, value: String) {
            now = value
            saved.edit { putString(key, value) }
        }
    }

    var highQuality by Flag("high_quality", true)
    var loudness by Flag("loudness", true)
    var autoplay by Flag("autoplay", true)
    var wifiDownloads by Flag("wifi_downloads", true)
    var restricted by Flag("restricted", false)
    var videos by Flag("videos", true)
    /** Which side of the app shows: YouTube Music's or Bandcamp's. */
    var bandcamp by Flag("bandcamp", false)
    var roomName by Text("room_name", "")
    var contentLanguage by Text("content_language", Locale.getDefault().toLanguageTag())
    var contentCountry by Text("content_country", Locale.getDefault().country)

    private var lookName by Text("look", Look.System.name)
    var look: Look
        get() = Look.entries.find { it.name == lookName } ?: Look.System
        set(value) {
            lookName = value.name
        }

    fun applyTo(core: SpinCore) {
        core.setHighQuality(highQuality)
        core.setRestricted(restricted)
        core.setContentLocale(contentLanguage, contentCountry)
    }

    /** True when it was kept. */
    fun setBandcampFirst(core: SpinCore, on: Boolean): Boolean = try {
        core.setBandcampFirst(on)
        true
    } catch (_: CoreException) {
        false
    }
}

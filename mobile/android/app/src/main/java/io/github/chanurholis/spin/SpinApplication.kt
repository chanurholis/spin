package io.github.chanurholis.spin

import android.app.Application
import android.content.Context
import android.widget.Toast
import androidx.compose.runtime.staticCompositionLocalOf
import io.github.chanurholis.spin.data.Account
import io.github.chanurholis.spin.data.Downloads
import io.github.chanurholis.spin.data.Secrets
import io.github.chanurholis.spin.data.Settings
import io.github.chanurholis.spin.playback.Playback
import io.github.chanurholis.spin.playback.Together
import io.github.chanurholis.spin.playback.Turntable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import uniffi.spin_core.CoreConfig
import uniffi.spin_core.CoreException
import uniffi.spin_core.SpinCore
import java.util.Locale

class SpinApplication : Application() {
    lateinit var graph: Graph
        private set

    override fun onCreate() {
        super.onCreate()
        graph = Graph(this)
    }
}

/**
 * What lives as long as the process: the screen comes and goes while music plays.
 * Everything here is used on the main thread; the core has its own.
 */
class Graph(private val context: Context) {
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    val settings = Settings(context)
    val core: SpinCore = SpinCore(
        CoreConfig(
            dataDir = context.filesDir.resolve("core").path,
            downloadsDir = context.filesDir.resolve("downloads").path,
            language = Locale.getDefault().toLanguageTag(),
            country = Locale.getDefault().country,
            aacOnly = false,
        ),
        Secrets(context),
    )
    val downloads = Downloads(context, this)
    val account = Account(this)
    val playback = Playback(context, this)
    val turntable = Turntable(this)
    val together = Together(this)

    /** Pages already loaded, so that going back shows them at once. */
    val pages = object : LinkedHashMap<String, Any>(32, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, Any>) = size > 40
    }

    init {
        settings.applyTo(core)
        playback.restore()
    }

    fun text(id: Int, vararg args: Any): String = context.getString(id, *args)

    fun say(text: String) {
        if (text.isNotBlank()) Toast.makeText(context, text, Toast.LENGTH_SHORT).show()
    }

    fun say(id: Int, vararg args: Any) = say(text(id, *args))

    fun say(problem: CoreException) = say(words(problem))

    fun words(problem: CoreException): String = when (problem) {
        is CoreException.Offline -> text(R.string.offline_title)
        is CoreException.SignInNeeded -> text(R.string.sign_in_needed)
        is CoreException.Failed -> problem.reason
    }
}

val Context.graph: Graph get() = (applicationContext as SpinApplication).graph

val LocalGraph = staticCompositionLocalOf<Graph> { error("no graph") }

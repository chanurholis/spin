package io.github.chanurholis.spin

import android.Manifest
import android.content.ComponentName
import android.content.Intent
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.lifecycle.lifecycleScope
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.google.common.util.concurrent.ListenableFuture
import io.github.chanurholis.spin.playback.PlaybackService
import io.github.chanurholis.spin.ui.LocalNav
import io.github.chanurholis.spin.ui.Nav
import io.github.chanurholis.spin.ui.Page
import io.github.chanurholis.spin.ui.Shell
import io.github.chanurholis.spin.ui.theme.DarkPalette
import io.github.chanurholis.spin.ui.theme.LightPalette
import io.github.chanurholis.spin.ui.theme.WithPalette
import io.github.chanurholis.spin.ui.theme.isDark
import kotlinx.coroutines.launch
import uniffi.spin_core.CoreException
import uniffi.spin_core.Destination

class MainActivity : ComponentActivity() {
    private val nav = Nav()
    private var controller: ListenableFuture<MediaController>? = null
    private val askNotifications = registerForActivityResult(ActivityResultContracts.RequestPermission()) {}

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        if (savedInstanceState == null) open(intent)
        setContent {
            val dark = isDark(graph.settings.look)
            LaunchedEffect(dark) {
                // The bars' icons follow the app's own theme, which can differ from the phone's.
                val clear = android.graphics.Color.TRANSPARENT
                val style = if (dark) SystemBarStyle.dark(clear) else SystemBarStyle.light(clear, clear)
                enableEdgeToEdge(style, style)
            }
            WithPalette(if (dark) DarkPalette else LightPalette) {
                CompositionLocalProvider(LocalGraph provides graph, LocalNav provides nav) { Shell() }
            }
        }
        // For the player's notification, which Android 13 and later ask about.
        if (Build.VERSION.SDK_INT >= 33 && savedInstanceState == null) askNotifications.launch(Manifest.permission.POST_NOTIFICATIONS)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        open(intent)
    }

    /** Starts the playback service with the screen; it stays for as long as music plays. */
    override fun onStart() {
        super.onStart()
        controller = MediaController.Builder(this, SessionToken(this, ComponentName(this, PlaybackService::class.java))).buildAsync()
    }

    override fun onStop() {
        controller?.let(MediaController::releaseFuture)
        controller = null
        graph.playback.save()
        super.onStop()
    }

    /** A link opened with Spin, or text shared to it. */
    private fun open(intent: Intent) {
        val text = when (intent.action) {
            Intent.ACTION_VIEW -> intent.dataString
            Intent.ACTION_SEND -> intent.getStringExtra(Intent.EXTRA_TEXT)
            else -> null
        } ?: return
        lifecycleScope.launch {
            try {
                when (val to = graph.core.openLink(text)) {
                    is Destination.Song -> graph.playback.playRadio(to.track)
                    is Destination.Album -> nav.open(Page.Album(to.id))
                    is Destination.Playlist -> nav.open(Page.Playlist(to.id))
                    is Destination.Artist -> nav.open(Page.Artist(to.id))
                    is Destination.Room -> {
                        nav.open(Page.Together)
                        graph.together.join(to.code)
                    }
                    null -> graph.say(R.string.search_none, text)
                }
            } catch (e: CoreException) {
                graph.say(e)
            }
        }
    }
}

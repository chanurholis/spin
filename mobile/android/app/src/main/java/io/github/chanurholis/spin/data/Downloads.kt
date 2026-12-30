package io.github.chanurholis.spin.data

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.IBinder
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import io.github.chanurholis.spin.Graph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.graph
import kotlinx.coroutines.launch
import uniffi.spin_core.Download
import uniffi.spin_core.DownloadListener
import uniffi.spin_core.DownloadState
import uniffi.spin_core.Track

/** The songs on this phone, and the ones on their way. The core does the downloading. */
class Downloads(private val context: Context, private val graph: Graph) {
    var all by mutableStateOf(graph.core.downloads().associateBy { it.track.id })
        private set
    val running: List<Download> get() = all.values.filter { it.state == DownloadState.WAITING || it.state == DownloadState.RUNNING }

    /** Told when `all` changes: the service, which ends once nothing is left to do. */
    var watcher: (() -> Unit)? = null

    init {
        graph.core.setDownloadListener(object : DownloadListener {
            override fun changed(download: Download) = tell { all = all + (download.track.id to download) }

            override fun idle() = tell {}
        })
    }

    private fun tell(change: () -> Unit) {
        graph.scope.launch {
            change()
            watcher?.invoke()
        }
    }

    operator fun get(id: String): Download? = all[id]

    fun add(tracks: List<Track>) {
        val new = tracks.filter { all[it.id]?.state.let { state -> state == null || state == DownloadState.FAILED } }
        if (new.isEmpty()) return
        if (graph.settings.wifiDownloads && metered()) return graph.say(R.string.download_wifi_needed)
        graph.core.download(new)
        all = graph.core.downloads().associateBy { it.track.id }
        graph.say(R.string.download_starting)
        // Keeps the phone from putting the app to sleep before they're done.
        ContextCompat.startForegroundService(context, Intent(context, DownloadService::class.java))
    }

    fun remove(id: String) {
        graph.core.removeDownload(id)
        all = all - id
    }

    private fun metered(): Boolean {
        val network = context.getSystemService(ConnectivityManager::class.java)
        val can = network.getNetworkCapabilities(network.activeNetwork)
        return can?.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED) != true
    }
}

/** Only the notification that keeps downloads going while the app is off the screen. */
class DownloadService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val downloads = graph.downloads
        getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(CHANNEL, getString(R.string.notification_downloads), NotificationManager.IMPORTANCE_LOW),
        )
        ServiceCompat.startForeground(this, ID, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
        downloads.watcher = {
            if (downloads.running.isEmpty()) stopSelf()
            else getSystemService(NotificationManager::class.java).notify(ID, notification())
        }
        // They can be done before this starts.
        if (downloads.running.isEmpty()) stopSelf()
        return START_NOT_STICKY
    }

    private fun notification() = NotificationCompat.Builder(this, CHANNEL).run {
        val running = graph.downloads.running
        val now = running.firstOrNull { it.state == DownloadState.RUNNING } ?: running.firstOrNull()
        setSmallIcon(R.drawable.ic_mark)
        setContentTitle(getString(R.string.notification_downloading))
        now?.let {
            setContentText(it.track.title)
            setProgress(100, (it.progress * 100).toInt(), it.state == DownloadState.WAITING)
        }
        setOngoing(true)
        setOnlyAlertOnce(true)
        build()
    }

    /** Android's limit on a day's downloading in the background: the rest waits for the app. */
    override fun onTimeout(startId: Int, fgsType: Int) = stopSelf()

    override fun onDestroy() {
        graph.downloads.watcher = null
        super.onDestroy()
    }

    private companion object {
        const val CHANNEL = "downloads"
        const val ID = 2
    }
}

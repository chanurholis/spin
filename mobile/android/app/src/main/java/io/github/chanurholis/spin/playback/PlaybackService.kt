package io.github.chanurholis.spin.playback

import android.app.PendingIntent
import android.content.Intent
import androidx.annotation.OptIn
import androidx.media3.common.C
import androidx.media3.common.ForwardingSimpleBasePlayer
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.DefaultMediaNotificationProvider
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import io.github.chanurholis.spin.MainActivity
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.graph

/** Keeps the music going off the screen, with its notification and the lock screen's player. */
@OptIn(UnstableApi::class)
class PlaybackService : MediaSessionService() {
    private var session: MediaSession? = null

    override fun onCreate() {
        super.onCreate()
        val playback = graph.playback
        val player = SessionPlayer(playback)
        playback.changed = player::refresh
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        session = MediaSession.Builder(this, player).setSessionActivity(open).build()
        setMediaNotificationProvider(
            DefaultMediaNotificationProvider.Builder(this)
                .setChannelId("playback")
                .setChannelName(R.string.notification_channel)
                .build()
                .apply { setSmallIcon(R.drawable.ic_mark) },
        )
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = session

    /** Swiped out of the recent apps: music goes on, a paused player goes. */
    override fun onTaskRemoved(rootIntent: Intent?) {
        graph.playback.save()
        if (!graph.playback.playing) stopSelf()
    }

    override fun onDestroy() {
        graph.playback.changed = null
        // Not the player: it's the app's, and the screen can start it again.
        session?.release()
        session = null
        super.onDestroy()
    }
}

/**
 * The player as the system sees it: always the song on, also while its address is looked
 * for, with a next and a previous that go through the queue.
 */
@OptIn(UnstableApi::class)
private class SessionPlayer(private val playback: Playback) : ForwardingSimpleBasePlayer(playback.player) {
    fun refresh() = invalidateState()

    override fun getState(): State {
        val state = super.getState()
        val row = playback.rows.getOrNull(playback.index) ?: return state
        val length = playback.durationMs
        val item = MediaItemData.Builder(row.key)
            .setMediaItem(playback.item(row.track))
            .setDurationUs(if (length > 0) length * 1000 else C.TIME_UNSET)
            .setIsSeekable(true)
            .build()
        val commands = Player.Commands.Builder()
            .addAll(state.availableCommands)
            .removeAll(Player.COMMAND_SET_MEDIA_ITEM, Player.COMMAND_CHANGE_MEDIA_ITEMS, Player.COMMAND_SET_SHUFFLE_MODE, Player.COMMAND_SET_REPEAT_MODE)
            .addAll(
                Player.COMMAND_PLAY_PAUSE,
                Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM,
                Player.COMMAND_SEEK_TO_NEXT,
                Player.COMMAND_SEEK_TO_PREVIOUS,
                Player.COMMAND_GET_CURRENT_MEDIA_ITEM,
                Player.COMMAND_GET_TIMELINE,
                Player.COMMAND_GET_METADATA,
            )
            .build()
        val shown = state.buildUpon()
            .setPlaylist(listOf(item))
            .setCurrentMediaItemIndex(0)
            .setAvailableCommands(commands)
        if (playback.loading || playback.player.mediaItemCount == 0) {
            shown.setContentPositionMs(playback.startMs)
                .setPlayWhenReady(playback.playing, Player.PLAY_WHEN_READY_CHANGE_REASON_USER_REQUEST)
                .setPlayerError(null)
                .setPlaybackState(if (playback.loading) Player.STATE_BUFFERING else Player.STATE_IDLE)
        }
        return shown.build()
    }

    override fun handleSetPlayWhenReady(playWhenReady: Boolean): ListenableFuture<*> = done { if (playWhenReady != playback.playing) playback.toggle() }

    override fun handlePrepare(): ListenableFuture<*> = done { }

    override fun handleStop(): ListenableFuture<*> = done { if (playback.playing) playback.toggle() }

    override fun handleSeek(mediaItemIndex: Int, positionMs: Long, seekCommand: Int): ListenableFuture<*> = done {
        when (seekCommand) {
            Player.COMMAND_SEEK_TO_NEXT, Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM -> playback.next()
            Player.COMMAND_SEEK_TO_PREVIOUS, Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM -> playback.previous()
            else -> playback.seekTo(if (positionMs == C.TIME_UNSET) 0 else positionMs)
        }
    }

    private fun done(what: () -> Unit): ListenableFuture<*> {
        what()
        return Futures.immediateVoidFuture()
    }
}

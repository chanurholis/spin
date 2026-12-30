package io.github.chanurholis.spin.playback

import android.content.Context
import android.os.SystemClock
import androidx.annotation.OptIn
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.net.toUri
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.ExoPlayer
import io.github.chanurholis.spin.Graph
import io.github.chanurholis.spin.R
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import uniffi.spin_core.AudioStream
import uniffi.spin_core.CoreException
import uniffi.spin_core.RoomAsk
import uniffi.spin_core.RoomRow
import uniffi.spin_core.SavedQueue
import uniffi.spin_core.StreamKind
import uniffi.spin_core.StreamOrigin
import uniffi.spin_core.Track
import kotlin.math.abs
import kotlin.math.pow

enum class Repeat { Off, All, One }

/** A song in the queue. `key` tells two rows of one song apart. */
data class QueueRow(
    val key: Long,
    val track: Track,
    /** Added by autoplay, not by the listener. */
    val auto: Boolean = false,
    val entry: String? = null,
    val owner: String? = null,
    val addedBy: String? = null,
)

/**
 * The queue and the player. The core says where each song is played from, so the player
 * holds only the song on and, near its end, the next, for no gap between them.
 */
@OptIn(UnstableApi::class)
class Playback(private val context: Context, private val graph: Graph) {
    var rows by mutableStateOf<List<QueueRow>>(emptyList())
        private set
    var index by mutableIntStateOf(-1)
        private set
    /** Whether it should sound, also while it's still loading. */
    var playing by mutableStateOf(false)
        private set
    var loading by mutableStateOf(false)
        private set
    /** What the song on plays from. */
    var stream by mutableStateOf<AudioStream?>(null)
        private set
    var repeat by mutableStateOf(Repeat.Off)
        private set
    /** The queue's order before it was shuffled. */
    var shuffled by mutableStateOf(false)
        private set
    private var ordered: List<Long> = emptyList()

    var speed by mutableFloatStateOf(1f)
        private set
    /** The turntable's speed, while a record of its is on: it bends the pitch too. */
    private var recordSpeed: Float? = null

    /** What was opened to play this, such as an album's id. */
    var source by mutableStateOf<String?>(null)
        private set

    /** When the sleep timer ends, on the clock that runs while the phone sleeps. */
    var sleepAt by mutableStateOf<Long?>(null)
        private set
    var sleepAfterSong by mutableStateOf(false)
        private set

    val current: Track? get() = rows.getOrNull(index)?.track
    val currentKey: Long? get() = rows.getOrNull(index)?.key

    /** Told of changes the lock screen's player shows. */
    var changed: (() -> Unit)? = null

    private var lastKey = 0L
    private var loadJob: Job? = null
    private var aheadJob: Job? = null
    /** The next song, once the player holds it too. */
    private var ahead: Pair<Long, AudioStream>? = null
    /** Where the song on didn't play from. */
    private var tried: List<StreamOrigin> = emptyList()
    private var failures = 0
    /** Where a song that's still loading will start. */
    var startMs = 0L
        private set
    private var heardAt = 0L
    /** Whether `playStarted` was called for the song on. */
    private var counted = false
    /** Where the song before it was left. */
    private var leftAtMs = 0L

    val player: ExoPlayer = ExoPlayer.Builder(context)
        .setAudioAttributes(
            AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MUSIC).build(),
            true,
        )
        .setHandleAudioBecomingNoisy(true)
        .setWakeMode(C.WAKE_MODE_NETWORK)
        .build()

    init {
        player.addListener(object : Player.Listener {
            override fun onPlayWhenReadyChanged(playWhenReady: Boolean, reason: Int) {
                // Another app took the sound, or the headphones came out.
                if (!loading && reason != Player.PLAY_WHEN_READY_CHANGE_REASON_USER_REQUEST) {
                    playing = playWhenReady
                    if (!playWhenReady) save()
                }
            }

            override fun onPositionDiscontinuity(old: Player.PositionInfo, new: Player.PositionInfo, reason: Int) {
                if (reason == Player.DISCONTINUITY_REASON_AUTO_TRANSITION && old.mediaItemIndex != new.mediaItemIndex) onSlidIn(old.positionMs)
            }

            override fun onPlaybackStateChanged(state: Int) {
                if (state == Player.STATE_READY) {
                    failures = 0
                    count()
                }
                if (state == Player.STATE_ENDED && !loading) onEnded()
            }

            override fun onPlayerError(error: PlaybackException) = onFailed()
        })
        graph.scope.launch {
            while (isActive) {
                delay(1000)
                tick()
            }
        }
    }

    // What the listener does. A guest in a session asks the host instead.

    private fun asked(ask: RoomAsk) = graph.together.ask(ask)

    fun toggle() {
        if (asked(RoomAsk.Toggle)) return
        play(!playing)
    }

    fun play(on: Boolean) {
        if (current == null) return
        playing = on
        when {
            loading -> {}
            // Restored from the last run, or stopped by an error.
            player.mediaItemCount == 0 -> if (on) load(index, startMs)
            else -> {
                if (on && player.playbackState == Player.STATE_ENDED) player.seekTo(0)
                player.playWhenReady = on
            }
        }
        if (!on) save()
        changed?.invoke()
    }

    fun next() {
        if (asked(RoomAsk.Skip)) return
        val next = if (index + 1 < rows.size) index + 1 else if (repeat == Repeat.All) 0 else return
        start(next)
    }

    fun previous() {
        if (asked(RoomAsk.Previous)) return
        if (positionMs > 4000 || index <= 0) seek(0) else start(index - 1)
    }

    fun seekTo(ms: Long) {
        if (!asked(RoomAsk.Seek(ms.coerceAtLeast(0).toULong()))) seek(ms)
    }

    fun jump(row: Int) {
        if (asked(RoomAsk.Jump(row.toUInt()))) return
        start(row)
    }

    /** Plays these from the one at `at`, in place of the queue. */
    fun playAll(tracks: List<Track>, at: Int = 0, source: String? = null, positionMs: Long = 0, shuffle: Boolean = false) {
        if (tracks.isEmpty()) return
        if (asked(RoomAsk.PlayNow(tracks[at]))) return
        val new = tracks.map(::row)
        this.source = source
        ordered = emptyList()
        shuffled = false
        rows = new
        if (shuffle) {
            rows = new.shuffled()
            ordered = new.map { it.key }
            shuffled = true
        }
        start(if (shuffle) 0 else at, positionMs)
    }

    /** Plays a song, and then songs like it. */
    fun playRadio(track: Track, mix: String? = null) {
        if (asked(RoomAsk.PlayNow(track))) return
        playAll(listOf(track))
        extend(mix)
    }

    /** Plays a mix that has no first song of its own: an artist's, an album's. */
    fun playMix(song: String, mix: String?) {
        graph.scope.launch {
            try {
                playAll(graph.core.radio(song, mix))
            } catch (e: CoreException) {
                graph.say(e)
            }
        }
    }

    fun playNext(tracks: List<Track>) {
        if (graph.together.guest) return tracks.asReversed().forEach { asked(RoomAsk.PlayNext(it)) }
        insert(tracks.map(::row), index + 1)
        graph.say(R.string.queue_next_added)
    }

    fun addToQueue(tracks: List<Track>) {
        if (graph.together.guest) return tracks.forEach { asked(RoomAsk.Add(it)) }
        // Before what autoplay added, which only fills the end.
        val at = rows.indices.firstOrNull { it > index && rows[it].auto } ?: rows.size
        insert(tracks.map(::row), at)
        graph.say(R.string.queue_added)
    }

    fun remove(row: QueueRow) {
        val at = rows.indexOfFirst { it.key == row.key }
        if (at < 0 || at == index || graph.together.guest) return
        rows = rows - rows[at]
        if (at < index) index--
        queueChanged()
    }

    fun move(from: Int, to: Int) {
        if (graph.together.guest || from !in rows.indices || to !in rows.indices || from == to) return
        val key = currentKey
        rows = rows.toMutableList().apply { add(to, removeAt(from)) }
        index = rows.indexOfFirst { it.key == key }
        queueChanged()
    }

    fun toggleShuffle() {
        if (graph.together.guest || rows.isEmpty()) return
        val key = currentKey
        if (shuffled) {
            val place = ordered.withIndex().associate { (i, k) -> k to i }
            rows = rows.sortedBy { place[it.key] ?: Int.MAX_VALUE }
        } else {
            ordered = rows.map { it.key }
            rows = rows.take(index + 1) + rows.drop(index + 1).shuffled()
        }
        shuffled = !shuffled
        index = rows.indexOfFirst { it.key == key }
        queueChanged()
    }

    fun cycleRepeat() {
        if (graph.together.guest) return
        repeat = Repeat.entries[(repeat.ordinal + 1) % Repeat.entries.size]
        dropAhead()
    }

    fun changeSpeed(to: Float) {
        speed = to
        applySpeed()
    }

    fun sleep(minutes: Int?) {
        sleepAfterSong = false
        sleepAt = minutes?.let { SystemClock.elapsedRealtime() + it * 60_000L }
        minutes?.let { graph.say(R.string.sleep_set, it.toString()) }
    }

    fun sleepAfterThisSong() {
        sleepAt = null
        sleepAfterSong = true
        dropAhead()
        graph.say(R.string.sleep_set_end)
    }

    // Where it is.

    val positionMs: Long get() = if (loading || player.mediaItemCount == 0) startMs else player.currentPosition.coerceAtLeast(0)

    /** The song's length: the core's, as the player can take a file's for twice as long. */
    val durationMs: Long
        get() = stream?.durationMs?.toLong()
            ?: player.duration.takeIf { it != C.TIME_UNSET && it > 0 }
            ?: current?.duration?.let { it.toLong() * 1000 }
            ?: 0

    // The turntable.

    /** `null` when no record of the turntable's plays any more. */
    fun turnAt(speed: Float?) {
        if (recordSpeed == speed) return
        recordSpeed = speed
        applySpeed()
    }

    private fun applySpeed() {
        val record = recordSpeed
        player.playbackParameters = if (record != null) PlaybackParameters(record, record) else PlaybackParameters(speed)
    }

    // Listen together: what the host plays.

    /** A song of the room's queue as a row of this one. */
    private fun roomRow(of: RoomRow, key: Long? = null) =
        QueueRow(key ?: ++lastKey, of.track, false, of.entry, of.owner, of.addedBy)

    fun follow(queue: List<RoomRow>, at: Int, positionMs: Long, play: Boolean) {
        val same = queue.getOrNull(at)?.track?.id == current?.id && current != null
        // The rows still there keep their keys, so that the list doesn't jump.
        val known = rows.filter { it.entry != null }.associateBy { it.entry }
        val on = currentKey
        rows = queue.mapIndexed { i, r -> roomRow(r, if (same && i == at) on else known[r.entry]?.key?.takeIf { it != on }) }
        source = null
        shuffled = false
        if (at !in rows.indices) return stop()
        if (same) {
            index = at
            follow(positionMs, play)
        } else {
            start(at, positionMs, play)
        }
    }

    fun follow(positionMs: Long, play: Boolean) {
        if (current == null) return
        if (abs(this.positionMs - positionMs) > 1500) seek(positionMs)
        if (play != playing) play(play)
    }

    /** Puts in a song a guest added. */
    fun added(row: RoomRow, next: Boolean) = insert(listOf(roomRow(row)), if (next) index + 1 else rows.size)

    fun roomRows(): List<RoomRow> = rows.map { RoomRow(it.track, it.entry, it.owner, it.addedBy) }

    // How it's done.

    private fun row(track: Track) = QueueRow(++lastKey, track)

    private fun insert(new: List<QueueRow>, at: Int) {
        if (new.isEmpty()) return
        if (current == null) {
            rows = new
            return start(0)
        }
        rows = rows.toMutableList().apply { addAll(at.coerceIn(0, size), new) }
        if (shuffled) ordered = ordered + new.map { it.key }
        queueChanged()
    }

    private fun queueChanged() {
        if (ahead?.first != nextRow()?.key) dropAhead()
        save()
        changed?.invoke()
    }

    /** What plays by itself after this song. */
    private fun nextRow(): QueueRow? = when {
        repeat == Repeat.One || sleepAfterSong || graph.together.guest -> null
        index + 1 < rows.size -> rows[index + 1]
        repeat == Repeat.All -> rows.firstOrNull()
        else -> null
    }

    fun start(at: Int, positionMs: Long = 0, play: Boolean = true) {
        if (at !in rows.indices) return
        val leftAt = if (counted) this.positionMs else 0
        index = at
        playing = play
        tried = emptyList()
        leftAtMs = leftAt
        counted = false
        load(at, positionMs)
        save(positionMs)
        if (at == rows.lastIndex) extend(null)
    }

    private fun seek(ms: Long) {
        startMs = ms
        if (!loading) player.seekTo(ms)
        changed?.invoke()
    }

    private fun load(at: Int, positionMs: Long) {
        val row = rows[at]
        loadJob?.cancel()
        dropAhead()
        player.stop()
        player.clearMediaItems()
        stream = null
        startMs = positionMs
        loading = true
        changed?.invoke()
        val asked = SystemClock.elapsedRealtime()
        loadJob = graph.scope.launch {
            try {
                val found = graph.core.resolve(row.track, tried)
                stream = found
                // In a session the host played on while this was looked for.
                val late = if (graph.together.guest && playing) SystemClock.elapsedRealtime() - asked else 0
                player.setMediaSource(mediaSource(context, found, item(row.track)), startMs + late)
                player.volume = volume(found)
                applySpeed()
                loading = false
                player.playWhenReady = playing
                player.prepare()
                changed?.invoke()
            } catch (e: CoreException) {
                loading = false
                gaveUp(e)
            }
        }
    }

    private fun onFailed() {
        val from = stream
        // An address goes stale after some hours, a server refuses: another way in first.
        if (from != null && from.origin !in tried && tried.size < 4) {
            tried = tried + from.origin
            load(index, player.currentPosition.coerceAtLeast(0))
        } else {
            gaveUp(null)
        }
    }

    private fun gaveUp(why: CoreException?) {
        val title = current?.title.orEmpty()
        failures++
        val next = nextRow()
        if (why is CoreException.Offline || why is CoreException.SignInNeeded || failures > 3 || next == null) {
            playing = false
            graph.say(
                when (why) {
                    is CoreException.SignInNeeded -> graph.text(R.string.sign_in_song)
                    null -> graph.text(R.string.not_playable)
                    else -> graph.words(why)
                },
            )
            changed?.invoke()
        } else {
            graph.say(R.string.skipped, title)
            start(rows.indexOf(next))
        }
    }

    private fun onEnded() {
        when {
            graph.together.guest -> {}
            repeat == Repeat.One && !sleepAfterSong -> {
                leftAtMs = durationMs
                counted = false
                player.seekTo(0)
                player.playWhenReady = true
                count()
            }
            sleepAfterSong -> {
                sleepAfterSong = false
                play(false)
            }
            else -> nextRow()?.let { start(rows.indexOf(it)) } ?: run {
                playing = false
                player.playWhenReady = false
                graph.core.playEnded(durationMs / 1000.0)
                counted = false
                save(0)
                changed?.invoke()
            }
        }
    }

    /** The player went on to the song it held ready. */
    private fun onSlidIn(leftAt: Long) {
        val (key, found) = ahead ?: return
        ahead = null
        index = rows.indexOfFirst { it.key == key }.takeIf { it >= 0 } ?: return
        stream = found
        startMs = 0
        tried = emptyList()
        leftAtMs = leftAt
        counted = false
        player.volume = volume(found)
        player.removeMediaItems(0, player.currentMediaItemIndex)
        count()
        save(0)
        if (index == rows.lastIndex) extend(null)
        changed?.invoke()
    }

    private fun count() {
        val track = current ?: return
        if (counted) return
        counted = true
        heardAt = 0
        graph.core.playStarted(track, leftAtMs / 1000.0)
    }

    private fun tick() {
        sleepAt?.let {
            if (SystemClock.elapsedRealtime() >= it) {
                sleepAt = null
                if (playing) play(false)
            }
        }
        graph.together.tick()
        if (loading || !player.isPlaying) return
        val at = positionMs
        if (++heardAt % 5 == 0L) graph.core.playProgress(at / 1000.0)
        if (heardAt % 30 == 0L) save()
        // The player can hear a song's end later than it is (see `durationMs`).
        val length = stream?.durationMs?.toLong()
        if (length != null && stream?.kind == StreamKind.FILE && at > length + 1500) return onEnded()
        val left = durationMs - at
        if (left in 1..30_000 && ahead == null && aheadJob?.isActive != true) nextRow()?.let(::readyNext)
    }

    private fun readyNext(row: QueueRow) {
        aheadJob = graph.scope.launch {
            try {
                val found = graph.core.resolve(row.track, emptyList())
                if (nextRow()?.key != row.key || loading) return@launch
                player.addMediaSource(mediaSource(context, found, item(row.track)))
                ahead = row.key to found
            } catch (_: CoreException) {
                // It's asked for again when its turn comes, and says why then. Not before.
                delay(60_000)
            }
        }
    }

    private fun dropAhead() {
        aheadJob?.cancel()
        aheadJob = null
        if (ahead != null) {
            ahead = null
            if (player.mediaItemCount > 1) player.removeMediaItems(1, player.mediaItemCount)
        }
    }

    /** Fills the end of the queue with songs like the last one, when autoplay is on. */
    private fun extend(mix: String?) {
        // A record ends.
        if (source?.startsWith(Turntable.SOURCE) == true) return
        if (!graph.settings.autoplay || repeat != Repeat.Off || graph.together.guest) return
        val last = rows.lastOrNull() ?: return
        graph.scope.launch {
            try {
                val more = graph.core.radio(last.track.id, mix)
                // Something else plays by now.
                if (rows.lastOrNull()?.key != last.key) return@launch
                val have = rows.mapTo(HashSet()) { it.track.id }
                rows = rows + more.filter { it.id !in have }.map { QueueRow(++lastKey, it, auto = true) }
                queueChanged()
            } catch (_: CoreException) {
                // The queue just ends.
            }
        }
    }

    fun stop() {
        loadJob?.cancel()
        loading = false
        playing = false
        player.stop()
        player.clearMediaItems()
        if (counted) graph.core.playEnded(positionMs / 1000.0)
        counted = false
        ahead = null
        rows = emptyList()
        index = -1
        stream = null
        save()
        changed?.invoke()
    }

    private fun volume(stream: AudioStream): Float {
        val over = stream.loudnessDb ?: return 1f
        // Louder than YouTube's reference is turned down; quieter stays as it is, as there's
        // no turning up without clipping.
        return if (graph.settings.loudness && over > 0) 10f.pow(-over / 20f) else 1f
    }

    fun loudnessChanged() {
        stream?.let { player.volume = volume(it) }
    }

    fun item(track: Track): MediaItem = MediaItem.Builder()
        .setMediaId(track.id)
        .setMediaMetadata(
            MediaMetadata.Builder()
                .setTitle(track.title)
                .setArtist(track.artistLine)
                .setAlbumTitle(track.album?.name)
                .setArtworkUri((track.artwork.medium ?: track.artwork.small)?.toUri())
                .setIsPlayable(true)
                .setIsBrowsable(false)
                .build(),
        )
        .build()

    // From one run to the next.

    fun save(positionMs: Long = this.positionMs) {
        // A session's queue is the host's.
        if (graph.together.guest) return
        val from = (index - 50).coerceAtLeast(0)
        val songs = rows.drop(from).take(250).map { it.track }
        graph.core.saveQueue(SavedQueue(songs, (index - from).coerceAtLeast(0).toUInt(), positionMs / 1000.0))
    }

    fun restore() {
        val saved = graph.core.savedQueue() ?: return
        rows = saved.songs.map(::row)
        index = saved.index.toInt()
        startMs = (saved.position * 1000).toLong()
    }
}

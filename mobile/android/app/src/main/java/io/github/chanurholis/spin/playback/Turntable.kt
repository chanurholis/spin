package io.github.chanurholis.spin.playback

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import io.github.chanurholis.spin.Graph
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import uniffi.spin_core.CoreException
import uniffi.spin_core.RecordSpot
import uniffi.spin_core.Tile
import uniffi.spin_core.TileTarget
import uniffi.spin_core.Track
import uniffi.spin_core.recordPlace
import uniffi.spin_core.recordSpeed
import uniffi.spin_core.recordSpot

/** The turntable: the record on it, and where its switches and arm are. */
class Turntable(private val graph: Graph) {
    var record by mutableStateOf<Tile?>(null)
        private set
    var songs by mutableStateOf<List<Track>>(emptyList())
        private set
    var motor by mutableStateOf(false)
        private set
    /** The stylus is on the record. */
    var down by mutableStateOf(false)
        private set
    /** 45 RPM, not 33⅓. */
    var fast by mutableStateOf(false)
        private set
    var pitch by mutableFloatStateOf(0f)
        private set
    /** Where the stylus was set down or lifted, from 0 at the edge to 1 at the end. */
    private var cue by mutableFloatStateOf(0f)
    private var loading: Job? = null

    val sevenInch: Boolean get() = record?.sevenInch == true
    val durations: List<UInt?> get() = songs.map { it.duration }
    private val source: String? get() = (record?.target as? TileTarget.Album)?.let { SOURCE + it.id }
    /** The player plays this record. */
    private val on: Boolean get() = source != null && graph.playback.source == source

    init {
        graph.scope.launch {
            // Paused or started from the lock screen, or something else was played.
            snapshotFlow { on to graph.playback.playing }.collect { (on, playing) ->
                when {
                    !on -> {
                        motor = false
                        down = false
                    }
                    playing -> {
                        motor = true
                        down = true
                    }
                    motor && down -> {
                        cue = place
                        down = false
                    }
                }
                turn()
            }
        }
    }

    /** Where the stylus is over the record. */
    val place: Float
        get() {
            val playback = graph.playback
            val song = if (on) songs.indexOfFirst { it.id == playback.current?.id } else -1
            val length = playback.durationMs
            return if (!down || song < 0 || length <= 0) cue
            else recordPlace(durations, RecordSpot(song.toUInt(), (playback.positionMs.toFloat() / length).coerceIn(0f, 1f)))
        }

    /** Puts a record on, and plays it from the start. */
    fun putOn(tile: Tile) {
        val album = tile.target as? TileTarget.Album ?: return
        loading?.cancel()
        loading = graph.scope.launch {
            try {
                val list = graph.core.album(album.id)
                record = tile
                songs = list.rows.map { it.track }
                fast = tile.sevenInch
                motor = true
                lower(0f)
            } catch (e: CoreException) {
                graph.say(e)
            }
        }
    }

    fun startStop() {
        if (motor) {
            cue = place
            motor = false
            if (on) graph.playback.play(false)
        } else {
            motor = true
            if (down) lower(cue)
        }
    }

    fun liftOrLower() = if (down) lift() else lower(cue)

    fun lift() {
        cue = place
        down = false
        if (on) graph.playback.play(false)
    }

    /** Sets the stylus down: what's there plays, if the platter turns. */
    fun lower(at: Float) {
        cue = at
        down = true
        if (!motor || songs.isEmpty()) return
        val spot = recordSpot(durations, at)
        val song = spot.song.toInt()
        val from = ((songs[song].duration?.toLong() ?: 0) * 1000 * spot.within).toLong()
        val playback = graph.playback
        if (on && playback.current?.id == songs[song].id) {
            playback.seekTo(from)
            playback.play(true)
        } else {
            playback.playAll(songs, song, source, from)
        }
        turn()
    }

    fun turnAt(fast: Boolean) {
        this.fast = fast
        turn()
    }

    fun pitchTo(pitch: Float) {
        this.pitch = pitch
        turn()
    }

    private fun turn() = graph.playback.turnAt(if (on) recordSpeed(sevenInch, fast, pitch) else null)

    companion object {
        /** Starts the `Playback.source` of what the turntable plays. */
        const val SOURCE = "deck:"
    }
}

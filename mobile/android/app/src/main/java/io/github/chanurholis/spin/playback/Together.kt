package io.github.chanurholis.spin.playback

import android.os.Build
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.github.chanurholis.spin.Graph
import io.github.chanurholis.spin.R
import kotlinx.coroutines.launch
import uniffi.spin_core.Room
import uniffi.spin_core.RoomAsk
import uniffi.spin_core.RoomEvent
import uniffi.spin_core.RoomListener
import uniffi.spin_core.RoomMember
import uniffi.spin_core.RoomPlayback
import uniffi.spin_core.isBandcamp
import uniffi.spin_core.newRoomCode
import uniffi.spin_core.roomLink

/** Listen together: the room this phone is in, as its host or a guest. */
class Together(private val graph: Graph) {
    private var room by mutableStateOf<Room?>(null)
    var joined by mutableStateOf(false)
        private set
    var members by mutableStateOf<List<RoomMember>>(emptyList())
        private set
    var you by mutableStateOf("")
        private set
    var host by mutableStateOf("")
        private set
    private var guestsControl by mutableStateOf(false)
    private var guestsAdd by mutableStateOf(true)
    private var guestsPlayNow = false

    val active: Boolean get() = room != null
    val code: String get() = room?.code().orEmpty()
    val link: String get() = roomLink(code)
    val hosting: Boolean get() = room != null && host == you
    val guest: Boolean get() = room != null && host != you
    val control: Boolean get() = guestsControl
    val add: Boolean get() = guestsAdd

    val name: String get() = graph.settings.roomName.ifBlank { graph.account.info?.name ?: Build.MODEL }

    fun create() = open(newRoomCode(), true)

    fun join(code: String) = open(code, false)

    private fun open(code: String, create: Boolean) {
        leave()
        joined = false
        members = emptyList()
        guestsControl = false
        guestsAdd = true
        // Until the relay says: whoever makes a room is its host.
        you = ME
        host = if (create) ME else ""
        lateinit var opened: Room
        opened = Room(code, create, name, object : RoomListener {
            // One of an old room can still come in after it was left.
            override fun happened(event: RoomEvent) {
                graph.scope.launch { if (room === opened) handle(event, opened) }
            }
        })
        room = opened
        if (create) opened.allow(guestsControl, guestsAdd, false, null)
    }

    fun allow(control: Boolean = guestsControl, add: Boolean = guestsAdd) {
        guestsControl = control
        guestsAdd = add
        room?.allow(control, add, false, null)
    }

    fun leave() {
        val left = room ?: return
        val hosted = hosting
        room = null
        joined = false
        left.leave(hosted)
        left.destroy()
        if (!hosted) graph.playback.play(false)
    }

    /** For a guest, asks the host in place of doing it here. False for everyone else. */
    fun ask(what: RoomAsk): Boolean {
        if (!guest) return false
        val track = when (what) {
            is RoomAsk.Add -> what.track
            is RoomAsk.PlayNext -> what.track
            is RoomAsk.PlayNow -> what.track
            else -> null
        }
        when {
            track != null && isBandcamp(track.id) -> graph.say(R.string.together_no_bandcamp)
            if (track != null) !guestsAdd else !guestsControl -> graph.say(R.string.together_not_allowed)
            else -> {
                room?.ask(if (what is RoomAsk.PlayNow && !guestsPlayNow) RoomAsk.PlayNext(what.track) else what)
                if (track != null) graph.say(R.string.together_asked)
            }
        }
        return true
    }

    /** Once a second: the core sends the room only what guests would notice. */
    fun tick() {
        if (!hosting || !joined) return
        val playback = graph.playback
        room?.publish(playback.roomRows(), playback.index.coerceAtLeast(0).toUInt(), playback.positionMs.toULong(), playback.playing)
    }

    private fun handle(event: RoomEvent, from: Room) {
        when (event) {
            is RoomEvent.Joined -> {
                joined = true
                you = event.you
                host = event.host
                members = event.members
                if (hosting) {
                    from.allow(guestsControl, guestsAdd, false, null)
                } else {
                    guestsControl = event.guestsControl
                    guestsAdd = event.guestsAdd
                }
            }
            is RoomEvent.Members -> {
                host = event.host
                members = event.members
            }
            is RoomEvent.Allowed -> {
                guestsControl = event.guestsControl
                guestsAdd = event.guestsAdd
            }
            is RoomEvent.Queue -> {
                guestsPlayNow = event.playNow
                graph.playback.follow(event.rows, event.index.toInt(), event.playback.positionMs.toLong(), event.playback.playing)
            }
            is RoomEvent.Playback -> follow(event.playback)
            is RoomEvent.Asked -> asked(event)
            is RoomEvent.Notice -> graph.say(event.text)
            is RoomEvent.Reconnecting -> joined = false
            is RoomEvent.Closed -> {
                val hosted = hosting
                room = null
                joined = false
                from.destroy()
                if (!hosted) graph.playback.play(false)
                graph.say(event.reason)
            }
        }
    }

    private fun follow(now: RoomPlayback) {
        if (graph.playback.current?.id == now.song) graph.playback.follow(now.positionMs.toLong(), now.playing)
    }

    private fun asked(event: RoomEvent.Asked) {
        val playback = graph.playback
        when (val ask = event.ask) {
            is RoomAsk.Add -> playback.added(event.row, false)
            is RoomAsk.PlayNext -> playback.added(event.row, true)
            is RoomAsk.PlayNow -> {
                val first = playback.current == null
                playback.added(event.row, true)
                if (!first) playback.next()
            }
            is RoomAsk.Toggle -> playback.toggle()
            is RoomAsk.Skip -> playback.next()
            is RoomAsk.Previous -> playback.previous()
            is RoomAsk.Seek -> playback.seekTo(ask.positionMs.toLong())
            is RoomAsk.Jump -> playback.jump(ask.row.toInt())
        }
    }

    private companion object {
        const val ME = "me"
    }
}

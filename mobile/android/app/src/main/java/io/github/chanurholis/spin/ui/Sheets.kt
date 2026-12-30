package io.github.chanurholis.spin.ui

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.DrawableRes
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.theme.DarkPalette
import io.github.chanurholis.spin.ui.theme.LightPalette
import io.github.chanurholis.spin.ui.theme.SheetShape
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.WithPalette
import io.github.chanurholis.spin.ui.theme.isDark
import io.github.chanurholis.spin.ui.theme.palette
import java.text.NumberFormat
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.spin_core.CoreException
import uniffi.spin_core.DownloadState
import uniffi.spin_core.LibraryKind
import uniffi.spin_core.ListRow
import uniffi.spin_core.Rating
import uniffi.spin_core.Recognized
import uniffi.spin_core.TileTarget
import uniffi.spin_core.isBandcamp
import uniffi.spin_core.likedMusic
import uniffi.spin_core.recognizeSampleRate

/** Whatever sheet is open, over the page or the player. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Sheets() {
    val nav = LocalNav.current
    val sheet = nav.sheet ?: return
    WithPalette(if (isDark(LocalGraph.current.settings.look)) DarkPalette else LightPalette) {
        ModalBottomSheet({ nav.sheet = null }, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true), shape = SheetShape, containerColor = palette.surface) {
            Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(bottom = 16.dp)) {
                when (sheet) {
                    is Sheet.Song -> SongSheet(sheet)
                    is Sheet.AddTo -> AddToSheet(sheet.songs)
                    Sheet.Sleep -> SleepSheet()
                    Sheet.Recognize -> RecognizeSheet()
                }
            }
        }
    }
}

@Composable
private fun Item(@DrawableRes icon: Int, text: String, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onClick).heightIn(min = 52.dp).padding(horizontal = 24.dp),
        Arrangement.spacedBy(18.dp),
        Alignment.CenterVertically,
    ) {
        Glyph(icon, tint = palette.dim)
        Text(text, color = palette.ink, style = Type.body)
    }
}

fun share(context: Context, text: String) {
    val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text)
    context.startActivity(Intent.createChooser(send, null))
}

/** A song's or a list's address for others. */
fun link(id: String, path: String = "watch?v=") = when {
    id.startsWith("bc:radio:") -> "https://bandcamp.com/?show=" + id.removePrefix("bc:radio:")
    isBandcamp(id) -> id.removePrefix("bc:")
    else -> "https://music.youtube.com/$path$id"
}

@Composable
private fun SongSheet(sheet: Sheet.Song) {
    val track = sheet.track
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val context = LocalContext.current
    val account = graph.account
    val youtube = !isBandcamp(track.id)
    LaunchedEffect(track.id) { account.wantRating(track) }
    fun close(then: () -> Unit) {
        nav.sheet = null
        then()
    }
    Row(Modifier.padding(horizontal = 24.dp).padding(bottom = 12.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
        Cover(track.artwork, Modifier.size(56.dp), RoundedCornerShape(6.dp))
        Column(Modifier.weight(1f)) {
            Line(track.title, Type.name)
            Line(track.artistLine, Type.small, color = palette.dim)
        }
        if (youtube) {
            val rating = account.rating(track)
            IconAction(
                if (rating == Rating.DISLIKE) R.drawable.ic_thumbs_down_fill else R.drawable.ic_thumbs_down,
                stringResource(if (rating == Rating.DISLIKE) R.string.remove_dislike else R.string.dislike),
            ) { account.rate(track, if (rating == Rating.DISLIKE) Rating.NONE else Rating.DISLIKE) }
            IconAction(
                if (rating == Rating.LIKE) R.drawable.ic_heart_fill else R.drawable.ic_heart,
                stringResource(if (rating == Rating.LIKE) R.string.unlike else R.string.like),
                tint = if (rating == Rating.LIKE) palette.redText else palette.ink,
            ) { account.rate(track, if (rating == Rating.LIKE) Rating.NONE else Rating.LIKE) }
        }
    }
    Item(R.drawable.ic_list_end, stringResource(R.string.play_next)) { close { graph.playback.playNext(listOf(track)) } }
    Item(R.drawable.ic_list_music, stringResource(R.string.add_to_queue)) { close { graph.playback.addToQueue(listOf(track)) } }
    if (youtube) {
        Item(R.drawable.ic_radio, stringResource(R.string.radio)) { close { graph.playback.playRadio(track) } }
        Item(R.drawable.ic_list_plus, stringResource(R.string.add_to_playlist)) {
            if (account.signedIn) nav.sheet = Sheet.AddTo(listOf(track.id)) else close { nav.open(Page.SignIn) }
        }
    }
    val (playlist, setId) = sheet.playlist to sheet.setId
    if (playlist != null) {
        Item(R.drawable.ic_trash_2, stringResource(R.string.remove_from_playlist)) {
            close {
                graph.scope.launch {
                    try {
                        graph.core.removeFromPlaylist(playlist, listOf(ListRow(track, setId)))
                        account.changed()
                        graph.say(R.string.playlist_removed)
                    } catch (e: CoreException) {
                        graph.say(e)
                    }
                }
            }
        }
    }
    when (graph.downloads[track.id]?.state) {
        null, DownloadState.FAILED -> Item(R.drawable.ic_download, stringResource(R.string.download)) { close { graph.downloads.add(listOf(track)) } }
        else -> Item(R.drawable.ic_trash_2, stringResource(R.string.remove_download)) { close { graph.downloads.remove(track.id) } }
    }
    track.album?.id?.let { id -> Item(R.drawable.ic_disc_3, stringResource(R.string.go_to_album)) { nav.open(Page.Album(id)) } }
    track.artists.firstOrNull { it.id != null }?.id?.let { id -> Item(R.drawable.ic_user, stringResource(R.string.go_to_artist)) { nav.open(Page.Artist(id)) } }
    if (youtube) Item(R.drawable.ic_music, stringResource(R.string.related)) { nav.open(Page.Related(track.id)) }
    Item(R.drawable.ic_share_2, stringResource(R.string.share)) { close { share(context, link(track.id)) } }
}

@Composable
private fun AddToSheet(songs: List<String>) {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    var naming by remember { mutableStateOf(false) }
    ShelfTitle(stringResource(R.string.add_to_playlist))
    Item(R.drawable.ic_plus, stringResource(R.string.playlist_new)) { naming = true }
    val playlists = loaded("library:${LibraryKind.PLAYLISTS}") { graph.core.library(LibraryKind.PLAYLISTS) }
    playlists.Show { tiles ->
        Column {
            tiles.forEach { tile ->
                val id = (tile.target as? TileTarget.Playlist)?.id ?: return@forEach
                // Liking a song is what puts it there.
                if (id.removePrefix("VL") == likedMusic()) return@forEach
                Row(
                    Modifier.fillMaxWidth().clickable(role = Role.Button) {
                        nav.sheet = null
                        graph.scope.launch {
                            try {
                                val added = graph.core.addToPlaylist(id, songs)
                                graph.pages.remove("list:$id")
                                graph.say(if (added) R.string.playlist_added else R.string.playlist_has_it, tile.title)
                            } catch (e: CoreException) {
                                graph.say(e)
                            }
                        }
                    }.heightIn(min = 60.dp).padding(horizontal = 24.dp),
                    Arrangement.spacedBy(14.dp),
                    Alignment.CenterVertically,
                ) {
                    Cover(tile.artwork, Modifier.size(44.dp), RoundedCornerShape(6.dp))
                    Line(tile.title, Type.body)
                }
            }
        }
    }
    if (naming) NewPlaylist({ naming = false }) { name ->
        naming = false
        nav.sheet = null
        graph.scope.launch {
            try {
                graph.core.createPlaylist(name, songs)
                graph.account.changed()
                graph.say(R.string.playlist_added, name)
            } catch (e: CoreException) {
                graph.say(e)
            }
        }
    }
}

/** Asks for a new playlist's name. */
@Composable
fun NewPlaylist(close: () -> Unit, create: (String) -> Unit) =
    AskText(stringResource(R.string.playlist_new), stringResource(R.string.playlist_name), stringResource(R.string.playlist_create), close, create)

@Composable
fun AskText(title: String, label: String, action: String, close: () -> Unit, done: (String) -> Unit) {
    var text by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = close,
        confirmButton = { TextAction(action, color = if (text.isBlank()) palette.dim else palette.redText) { if (text.isNotBlank()) done(text.trim()) } },
        dismissButton = { TextAction(stringResource(R.string.cancel), color = palette.dim, onClick = close) },
        title = { Text(title, style = Type.shelf) },
        text = { OutlinedTextField(text, { text = it }, Modifier.fillMaxWidth(), label = { Text(label) }, singleLine = true) },
        containerColor = palette.surface,
    )
}

/** Asks before something that can't be undone. */
@Composable
fun AskFirst(question: String, action: String, close: () -> Unit, done: () -> Unit) {
    AlertDialog(
        onDismissRequest = close,
        confirmButton = { TextAction(action, onClick = done) },
        dismissButton = { TextAction(stringResource(R.string.cancel), color = palette.dim, onClick = close) },
        text = { Text(question, style = Type.body) },
        containerColor = palette.surface,
    )
}

@Composable
private fun SleepSheet() {
    val playback = LocalGraph.current.playback
    val nav = LocalNav.current
    ShelfTitle(stringResource(R.string.sleep_timer))
    if (playback.sleepAt != null || playback.sleepAfterSong) {
        Item(R.drawable.ic_x, stringResource(R.string.sleep_off)) { nav.sheet = null; playback.sleep(null) }
    }
    listOf(15, 30, 45, 60).forEach { minutes ->
        Item(R.drawable.ic_timer, stringResource(R.string.sleep_minutes, minutes.toString())) { nav.sheet = null; playback.sleep(minutes) }
    }
    Item(R.drawable.ic_music, stringResource(R.string.sleep_end)) { nav.sheet = null; playback.sleepAfterThisSong() }
    ShelfTitle(stringResource(R.string.speed))
    Chips(listOf(0.75f, 1f, 1.25f, 1.5f, 2f).map { speed ->
        Chip(stringResource(R.string.speed_value, NumberFormat.getInstance().format(speed)), playback.speed == speed) { playback.changeSpeed(speed) }
    })
}

private enum class Hearing { Listening, Identifying, Nothing, NotAllowed }

/** Listens to what plays around the phone and names it. */
@Composable
private fun RecognizeSheet() {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val context = LocalContext.current
    var now by remember { mutableStateOf(Hearing.Listening) }
    // Known by name, but not on YouTube Music as such.
    var named by remember { mutableStateOf<Recognized.Named?>(null) }
    var round by remember { mutableIntStateOf(0) }
    var allowed by remember { mutableStateOf(ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) }
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        allowed = it
        if (!it) now = Hearing.NotAllowed
    }
    LaunchedEffect(allowed, round) {
        if (!allowed) return@LaunchedEffect ask.launch(Manifest.permission.RECORD_AUDIO)
        // It would hear the phone's own music.
        if (graph.playback.playing) graph.playback.toggle()
        named = null
        now = Hearing.Listening
        try {
            val heard = listen()
            now = Hearing.Identifying
            when (val answer = graph.core.recognize(heard.toList())) {
                is Recognized.Nothing -> now = Hearing.Nothing
                is Recognized.Song -> {
                    nav.sheet = null
                    graph.playback.playRadio(answer.track)
                }
                is Recognized.Named -> named = answer
            }
        } catch (e: CoreException) {
            graph.say(e)
            now = Hearing.Nothing
        } catch (_: IllegalStateException) {
            // Another app has the microphone.
            now = Hearing.Nothing
        }
    }
    val waves = rememberInfiniteTransition(label = "listening")
    val grown by waves.animateFloat(0.85f, 1.12f, infiniteRepeatable(tween(900), RepeatMode.Reverse), label = "ring")
    Column(Modifier.fillMaxWidth().padding(24.dp), Arrangement.spacedBy(14.dp), Alignment.CenterHorizontally) {
        Box(Modifier.size(132.dp), Alignment.Center) {
            if (now == Hearing.Listening && allowed) Box(Modifier.size(120.dp).graphicsLayer { scaleX = grown; scaleY = grown }.clip(CircleShape).background(palette.red.copy(alpha = 0.25f)))
            Box(Modifier.size(88.dp).clip(CircleShape).background(palette.red), Alignment.Center) { Glyph(R.drawable.ic_mic, tint = palette.onRed, size = 34.dp) }
        }
        val (title, hint) = when (now) {
            Hearing.Listening -> R.string.recognize_listening to R.string.recognize_listening_hint
            Hearing.Identifying -> R.string.recognize_identifying to null
            Hearing.Nothing -> R.string.recognize_none to R.string.recognize_none_hint
            Hearing.NotAllowed -> R.string.recognize to R.string.recognize_permission
        }
        named?.let { song ->
            Text("${song.title}, ${song.artist}", color = palette.ink, style = Type.shelf, textAlign = TextAlign.Center)
            song.nearest?.let { track ->
                Text(stringResource(R.string.recognize_nearest), color = palette.dim, style = Type.small)
                SongRow(track, inset = 0.dp) {
                    nav.sheet = null
                    graph.playback.playRadio(track)
                }
            }
            Pill(stringResource(R.string.retry)) { round++ }
            return@Column
        }
        Text(stringResource(title), color = palette.ink, style = Type.shelf, textAlign = TextAlign.Center)
        if (hint != null) Text(stringResource(hint), color = palette.dim, style = Type.body, textAlign = TextAlign.Center)
        if (now == Hearing.Nothing) Pill(stringResource(R.string.retry)) { round++ }
    }
}

/** Ten seconds from the microphone, as the core takes them. */
@SuppressLint("MissingPermission")
private suspend fun listen(): FloatArray = withContext(Dispatchers.IO) {
    val rate = recognizeSampleRate().toInt()
    val least = AudioRecord.getMinBufferSize(rate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT)
    val mic = AudioRecord(MediaRecorder.AudioSource.MIC, rate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT, maxOf(least, rate))
    try {
        check(mic.state == AudioRecord.STATE_INITIALIZED)
        mic.startRecording()
        val heard = FloatArray(rate * 10)
        var at = 0
        while (at < heard.size) {
            ensureActive()
            val got = mic.read(heard, at, minOf(rate / 5, heard.size - at), AudioRecord.READ_BLOCKING)
            check(got > 0)
            at += got
        }
        heard
    } finally {
        mic.release()
    }
}

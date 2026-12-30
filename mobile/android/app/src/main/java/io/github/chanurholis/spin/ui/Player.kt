package io.github.chanurholis.spin.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.playback.Repeat
import io.github.chanurholis.spin.ui.theme.CardShape
import io.github.chanurholis.spin.ui.theme.PlayerPalette
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.WithPalette
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.delay
import uniffi.spin_core.Rating
import uniffi.spin_core.Track

/** Where the song is, read as often as something shows it. */
@Composable
fun position(everyMs: Long): Long {
    val playback = LocalGraph.current.playback
    var at by remember { mutableLongStateOf(playback.positionMs) }
    LaunchedEffect(everyMs, playback.playing, playback.loading, playback.currentKey) {
        at = playback.positionMs
        while (true) {
            delay(everyMs)
            at = playback.positionMs
        }
    }
    return at
}

@Composable
private fun PlayButton(size: Int, fill: Color = Color.Transparent, tint: Color = palette.ink) {
    val playback = LocalGraph.current.playback
    if (playback.loading && playback.playing) {
        // Still a button: a second tap stops what's coming.
        Box(Modifier.size(size.dp).clip(RoundedCornerShape(50)).background(fill).clickable { playback.toggle() }, Alignment.Center) {
            CircularProgressIndicator(Modifier.size((size * 0.4f).dp), tint, 2.5.dp)
        }
    } else {
        IconAction(
            if (playback.playing) R.drawable.ic_pause else R.drawable.ic_play,
            stringResource(if (playback.playing) R.string.pause else R.string.play),
            tint = tint,
            size = size.dp,
            iconSize = if (size > 60) 30.dp else 24.dp,
            fill = fill,
        ) { playback.toggle() }
    }
}

@Composable
private fun LikeButton(track: Track) {
    val account = LocalGraph.current.account
    LaunchedEffect(track.id) { account.wantRating(track) }
    val liked = account.rating(track) == Rating.LIKE
    IconAction(
        if (liked) R.drawable.ic_heart_fill else R.drawable.ic_heart,
        stringResource(if (liked) R.string.unlike else R.string.like),
        tint = if (liked) palette.redText else palette.ink,
    ) { account.rate(track, if (liked) Rating.NONE else Rating.LIKE) }
}

/** The bar over the tabs: the record on, turning. */
@Composable
fun MiniPlayer(modifier: Modifier = Modifier) {
    val playback = LocalGraph.current.playback
    val nav = LocalNav.current
    val track = playback.current ?: return
    val wide = !LocalFrame.current.compact
    val at = position(1000)
    val length = playback.durationMs
    val (red, line) = palette.red to palette.line
    val open = stringResource(R.string.now_playing)
    Row(
        modifier
            .fillMaxWidth()
            .clip(CardShape)
            .background(palette.raised)
            .drawBehind {
                val (inset, high) = 14.dp.toPx() to 2.dp.toPx()
                val room = size.width - 2 * inset
                drawRect(line, Offset(inset, size.height - high), Size(room, high))
                if (length > 0) drawRect(red, Offset(inset, size.height - high), Size(room * (at.toFloat() / length).coerceIn(0f, 1f), high))
            }
            .clickable(onClickLabel = open) { nav.player = Panel.Art }
            .pointerInput(Unit) {
                var pulled = 0f
                detectVerticalDragGestures(onDragStart = { pulled = 0f }, onDragEnd = { if (pulled < -40.dp.toPx()) nav.player = Panel.Art }) { _, by -> pulled += by }
            }
            .padding(start = 8.dp, end = 4.dp, top = 6.dp, bottom = 6.dp),
        Arrangement.spacedBy(10.dp),
        Alignment.CenterVertically,
    ) {
        Record(track.artwork.small, playback.playing && !playback.loading, Modifier.size(48.dp), track.artwork.boxed)
        Column(Modifier.weight(1f)) {
            Line(track.title, Type.name)
            Line(track.artistLine, Type.small, color = palette.dim)
        }
        if (wide) {
            LikeButton(track)
            IconAction(R.drawable.ic_skip_back, stringResource(R.string.previous)) { playback.previous() }
        }
        PlayButton(48)
        IconAction(R.drawable.ic_skip_forward, stringResource(R.string.next)) { playback.next() }
        if (wide) IconAction(R.drawable.ic_mic_vocal, stringResource(R.string.lyrics)) { nav.player = Panel.Lyrics }
    }
}

/** The whole player, dark in the cover's color whatever the theme. */
@Composable
fun NowPlaying(panel: Panel) {
    val nav = LocalNav.current
    val track = LocalGraph.current.playback.current
    val tone by animateColorAsState(coverTone(track?.artwork?.medium ?: track?.artwork?.small), tween(500))
    LaunchedEffect(track == null) { if (track == null) nav.player = null }
    if (track == null) return
    BackHandler { if (panel == Panel.Art) nav.player = null else nav.player = Panel.Art }
    WithPalette(PlayerPalette) {
        BoxWithConstraints(
            Modifier
                .fillMaxSize()
                .background(tone)
                // Nothing under it takes a touch meant for it.
                .pointerInput(Unit) { detectTapGestures { } }
                .windowInsetsPadding(WindowInsets.safeDrawing),
        ) {
            val frame = LocalFrame.current
            when {
                frame.twoColumns -> Row(Modifier.fillMaxSize().padding(horizontal = if (frame.short) 20.dp else 40.dp, vertical = if (frame.short) 4.dp else 16.dp), Arrangement.spacedBy(36.dp)) {
                    Column(Modifier.weight(5f).fillMaxHeight()) {
                        Top(track, frame.short)
                        Sleeve(track, Modifier.weight(1f))
                        Controls(track, frame.short)
                        if (!frame.short) Tools(panel, true)
                    }
                    Box(Modifier.weight(6f).fillMaxHeight()) { if (panel == Panel.Queue) QueueList() else LyricsView(track) }
                }
                else -> Column(Modifier.fillMaxSize().padding(horizontal = if (frame.compact) 24.dp else frame.width * 0.12f, vertical = 8.dp)) {
                    Top(track, false)
                    Box(Modifier.weight(1f).fillMaxWidth(), Alignment.Center) {
                        when (panel) {
                            Panel.Art -> Sleeve(track, Modifier.fillMaxSize())
                            Panel.Lyrics -> LyricsView(track)
                            Panel.Queue -> QueueList()
                        }
                    }
                    Controls(track, false)
                    Tools(panel, false)
                }
            }
        }
    }
}

@Composable
private fun Top(track: Track, short: Boolean) {
    val nav = LocalNav.current
    Row(
        Modifier.fillMaxWidth().pointerInput(Unit) {
            var pulled = 0f
            detectVerticalDragGestures(onDragStart = { pulled = 0f }, onDragEnd = { if (pulled > 60.dp.toPx()) nav.player = null }) { _, by -> pulled += by }
        },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconAction(R.drawable.ic_chevron_down, stringResource(R.string.close), iconSize = 26.dp) { nav.player = null }
        Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally) {
            if (!short) Line(track.album?.name ?: stringResource(R.string.now_playing), Type.name, align = TextAlign.Center)
        }
        IconAction(R.drawable.ic_ellipsis_vertical, stringResource(R.string.more)) { nav.sheet = Sheet.Song(track) }
    }
}

/** The sleeve with its record half out of it, which goes back in when the music stops. */
@Composable
private fun Sleeve(track: Track, modifier: Modifier) {
    val playback = LocalGraph.current.playback
    val out by animateFloatAsState(if (playback.playing) 1f else 0.25f, tween(700), label = "record")
    BoxWithConstraints(modifier.padding(vertical = 12.dp), Alignment.Center) {
        // The sleeve and as much of the record as sticks out of it.
        val side = minOf(maxWidth / 1.225f, maxHeight)
        Box(Modifier.size(side * 1.225f, side)) {
            Record(track.artwork.medium, playback.playing && !playback.loading, Modifier.size(side * 0.94f).absoluteOffset(side * 0.285f * out, side * 0.03f), track.artwork.boxed)
            Cover(track.artwork.large ?: track.artwork.medium, Modifier.size(side).shadow(18.dp, RoundedCornerShape(5.dp)), RoundedCornerShape(5.dp), track.artwork.boxed)
        }
    }
}

@Composable
private fun Controls(track: Track, short: Boolean) {
    val playback = LocalGraph.current.playback
    val nav = LocalNav.current
    Column(Modifier.fillMaxWidth()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Line(track.title, if (short) Type.name else Type.hero)
                val artist = track.artists.firstOrNull { it.id != null }
                Line(
                    track.artistLine,
                    Type.body,
                    if (artist != null) Modifier.clickable { nav.open(Page.Artist(artist.id!!)) } else Modifier,
                    palette.dim,
                )
            }
            LikeButton(track)
        }
        SeekBar()
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.CenterVertically) {
            IconAction(
                R.drawable.ic_shuffle,
                stringResource(R.string.shuffle),
                tint = if (playback.shuffled) palette.redText else palette.ink,
            ) { playback.toggleShuffle() }
            IconAction(R.drawable.ic_skip_back, stringResource(R.string.previous), iconSize = 28.dp) { playback.previous() }
            PlayButton(if (short) 54 else 70, Color.White, Color(0xFF111111))
            IconAction(R.drawable.ic_skip_forward, stringResource(R.string.next), iconSize = 28.dp) { playback.next() }
            IconAction(
                if (playback.repeat == Repeat.One) R.drawable.ic_repeat_1 else R.drawable.ic_repeat,
                stringResource(
                    when (playback.repeat) {
                        Repeat.Off -> R.string.repeat_off
                        Repeat.All -> R.string.repeat_all
                        Repeat.One -> R.string.repeat_one
                    },
                ),
                tint = if (playback.repeat == Repeat.Off) palette.ink else palette.redText,
            ) { playback.cycleRepeat() }
        }
    }
}

@Composable
private fun SeekBar() {
    val playback = LocalGraph.current.playback
    val length = playback.durationMs
    val at = position(250)
    var held by remember { mutableStateOf<Float?>(null) }
    val along = held ?: if (length > 0) (at.toFloat() / length).coerceIn(0f, 1f) else 0f
    val shown = (along * length).toLong()
    val label = stringResource(R.string.seek)
    val rest = palette.line
    Column {
        Box(
            Modifier
                .fillMaxWidth()
                .height(36.dp)
                .semantics {
                    contentDescription = label
                    stateDescription = clock(shown)
                    progressBarRangeInfo = ProgressBarRangeInfo(along, 0f..1f)
                    setProgress { to ->
                        playback.seekTo((to * length).toLong())
                        true
                    }
                }
                .pointerInput(length) {
                    detectTapGestures { playback.seekTo((it.x / size.width * length).toLong()) }
                }
                .pointerInput(length) {
                    detectDragGestures(
                        onDragStart = { held = (it.x / size.width).coerceIn(0f, 1f) },
                        onDragEnd = {
                            held?.let { playback.seekTo((it * length).toLong()) }
                            held = null
                        },
                        onDragCancel = { held = null },
                    ) { change, _ -> held = (change.position.x / size.width).coerceIn(0f, 1f) }
                }
                .drawBehind {
                    val (high, y) = 5.dp.toPx() to size.height / 2
                    val round = CornerRadius(high / 2)
                    drawRoundRect(rest, Offset(0f, y - high / 2), Size(size.width, high), round)
                    drawRoundRect(Color.White, Offset(0f, y - high / 2), Size(size.width * along, high), round)
                    drawCircle(Color.White, if (held != null) 10.dp.toPx() else 7.5.dp.toPx(), Offset(size.width * along, y))
                },
        )
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
            Text(clock(shown), color = palette.dim, style = Type.small)
            Text(clock(length), color = palette.dim, style = Type.small)
        }
    }
}

/** What else the player shows, or opens. */
@Composable
private fun Tools(panel: Panel, aside: Boolean) {
    val nav = LocalNav.current
    val graph = LocalGraph.current
    @Composable
    fun tool(icon: Int, label: Int, on: Boolean = false, onClick: () -> Unit) =
        IconAction(icon, stringResource(label), tint = if (on) palette.redText else palette.ink, fill = if (on) palette.raised else Color.Transparent, onClick = onClick)

    val lyrics = panel == Panel.Lyrics || aside && panel == Panel.Art
    Row(Modifier.fillMaxWidth().padding(top = 6.dp), Arrangement.SpaceAround) {
        tool(R.drawable.ic_mic_vocal, R.string.lyrics, lyrics) { nav.player = if (panel == Panel.Lyrics) Panel.Art else Panel.Lyrics }
        tool(R.drawable.ic_disc_3, R.string.nav_turntable) { nav.go(Tab.Turntable) }
        tool(R.drawable.ic_timer, R.string.sleep_timer, graph.playback.sleepAt != null || graph.playback.sleepAfterSong) { nav.sheet = Sheet.Sleep }
        tool(R.drawable.ic_users, R.string.nav_together, graph.together.active) { nav.open(Page.Together) }
        tool(R.drawable.ic_list_music, R.string.queue, panel == Panel.Queue) { nav.player = if (panel == Panel.Queue) Panel.Art else Panel.Queue }
    }
}

/** The big lyrics' size for the room. */
@Composable
fun lyricSize() = when {
    LocalFrame.current.short -> 22.sp
    LocalFrame.current.compact -> 27.sp
    else -> 32.sp
}

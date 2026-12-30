package io.github.chanurholis.spin.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.collectIsDraggedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.delay
import uniffi.spin_core.LyricLine
import uniffi.spin_core.LyricTiming
import uniffi.spin_core.LyricWord
import uniffi.spin_core.SongLyrics
import uniffi.spin_core.Track
import kotlin.math.abs

/** What `loaded` keeps: a song without lyrics is an answer too. */
private class Found(val lyrics: SongLyrics?)

@Composable
fun LyricsView(track: Track, modifier: Modifier = Modifier) {
    val graph = LocalGraph.current
    val found = loaded("lyrics:${track.id}") { Found(graph.core.lyrics(track)) }
    found.Show(modifier) { answer ->
        val lyrics = answer.lyrics
        if (lyrics == null || lyrics.lines.isEmpty()) {
            Notice(null, stringResource(R.string.lyrics_none), modifier, R.drawable.ic_mic_vocal)
        } else {
            Lines(lyrics, modifier)
        }
    }
}

@Composable
private fun Lines(lyrics: SongLyrics, modifier: Modifier) {
    val playback = LocalGraph.current.playback
    val timed = lyrics.timing != LyricTiming.PLAIN
    var at by remember { mutableLongStateOf(playback.positionMs) }
    LaunchedEffect(playback.playing, playback.loading) {
        at = playback.positionMs
        // Every frame, for the sweep over a word. The player's own clock moves in steps, so
        // between them it's this one's.
        var from = playback.positionMs
        var since = 0L
        while (timed && playback.playing && !playback.loading) withFrameMillis { now ->
            val real = playback.positionMs
            if (since == 0L || abs(real - (from + ((now - since) * playback.player.playbackParameters.speed).toLong())) > 80) {
                from = real
                since = now
            }
            at = from + ((now - since) * playback.player.playbackParameters.speed).toLong()
        }
    }
    // Paused, a seek still has to show.
    LaunchedEffect(playback.playing) { while (!playback.playing) { delay(300); at = playback.positionMs } }

    val now = if (timed) lyrics.lines.indexOfLast { it.startMs.toLong() <= at }.coerceAtLeast(0) else -1
    val list = rememberLazyListState()
    val dragged by list.interactionSource.collectIsDraggedAsState()
    var letGo by remember { mutableLongStateOf(0L) }
    LaunchedEffect(dragged) { if (dragged) letGo = System.currentTimeMillis() }
    BoxWithConstraints(modifier.fillMaxSize()) {
        val third = maxHeight * 0.3f
        LaunchedEffect(now) {
            // Someone reading ahead is left alone for a while.
            if (now >= 0 && !dragged && System.currentTimeMillis() - letGo > 3000) list.animateScrollToItem(now)
        }
        LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(top = if (timed) third else 12.dp, bottom = maxHeight * 0.5f)) {
            itemsIndexed(lyrics.lines) { i, line ->
                LineView(
                    line,
                    if (!timed) 0 else i.compareTo(now),
                    at,
                    lyrics.timing == LyricTiming.WORD,
                    if (timed) Modifier.clickable { playback.seekTo(line.startMs.toLong()) } else Modifier,
                )
            }
            item {
                Column(Modifier.padding(vertical = 24.dp), Arrangement.spacedBy(4.dp)) {
                    lyrics.songwriters.takeIf { it.isNotEmpty() }?.let { Text(it.joinToString(", "), color = palette.dim, style = Type.small) }
                    Text(stringResource(R.string.lyrics_source, lyrics.source), color = palette.dim, style = Type.small)
                }
            }
        }
    }
}

/** `place` is below 0 for a line that was sung, 0 for the one that is, above for what's to come. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun LineView(line: LyricLine, place: Int, at: Long, byWord: Boolean, modifier: Modifier) {
    val alpha by animateFloatAsState(if (place == 0) 1f else if (place < 0) 0.3f else 0.45f, label = "line")
    val size = lyricSize()
    val style = TextStyle(fontSize = size, lineHeight = size * 1.2f, fontWeight = FontWeight.Bold)
    val side = if (line.otherVoice) Alignment.End else Alignment.Start
    Column(modifier.fillMaxWidth().alpha(alpha).padding(vertical = 9.dp), Arrangement.spacedBy(4.dp), side) {
        when {
            line.instrumental -> Text("♪", color = palette.ink, style = style)
            place == 0 && byWord && line.words.isNotEmpty() ->
                FlowRow(horizontalArrangement = if (line.otherVoice) Arrangement.End else Arrangement.Start) { line.words.forEach { Word(it, at, style) } }
            else -> Text(line.text, color = palette.ink, style = style, textAlign = if (line.otherVoice) TextAlign.End else TextAlign.Start)
        }
        line.background.joinToString("") { it.text }.takeIf { it.isNotBlank() }?.let { Text(it, color = palette.ink, style = style.copy(fontSize = size * 0.7f, lineHeight = size * 0.9f)) }
        line.romanization?.takeIf { it.isNotBlank() }?.let { Text(it, color = palette.dim, style = Type.body) }
    }
}

/** A word that fills with white as it's sung. */
@Composable
private fun Word(word: LyricWord, at: Long, style: TextStyle) {
    val (from, to) = word.startMs.toLong() to word.endMs.toLong()
    val sung = if (to > from) ((at - from).toFloat() / (to - from)).coerceIn(0f, 1f) else if (at >= from) 1f else 0f
    val rest = Color.White.copy(alpha = 0.4f)
    val style2 = when (sung) {
        0f -> style.copy(color = rest)
        1f -> style.copy(color = Color.White)
        else -> style.copy(brush = Brush.horizontalGradient((sung - 0.08f).coerceAtLeast(0f) to Color.White, (sung + 0.08f).coerceAtMost(1f) to rest))
    }
    Text(word.text, style = style2)
}

package io.github.chanurholis.spin.ui

import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.playback.QueueRow
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.launch

/** The queue, in the player: a tap jumps to a song, the handle moves it. */
@Composable
fun QueueList(modifier: Modifier = Modifier) {
    val graph = LocalGraph.current
    val playback = graph.playback
    val rows = playback.rows
    val list = rememberLazyListState()
    val scope = rememberCoroutineScope()
    LaunchedEffect(Unit) { list.scrollToItem((playback.index - 1).coerceAtLeast(0)) }

    if (rows.isEmpty()) return Notice(null, stringResource(R.string.queue_empty), modifier, R.drawable.ic_list_music)
    var held by remember { mutableStateOf<Long?>(null) }
    var pulled by remember { mutableFloatStateOf(0f) }

    /** Moves the held row past the one it's half over. */
    fun drag(row: QueueRow, by: Float) {
        pulled += by
        val shown = list.layoutInfo.visibleItemsInfo
        val item = shown.find { it.key == row.key } ?: return
        val middle = item.offset + item.size / 2 + pulled
        val over = shown.find { it.key != row.key && middle > it.offset && middle < it.offset + it.size } ?: run {
            // At either end the list goes along.
            if (item.offset + pulled < 0 || item.offset + item.size + pulled > list.layoutInfo.viewportEndOffset) scope.launch { list.scrollBy(by) }
            return
        }
        pulled += item.offset - over.offset
        playback.move(item.index, over.index)
    }

    LazyColumn(modifier.fillMaxSize(), list, PaddingValues(vertical = 8.dp)) {
        itemsIndexed(rows, key = { _, row -> row.key }) { i, row ->
            val latest by rememberUpdatedState(row)
            val remove = stringResource(R.string.queue_remove)
            SongRow(
                row.track,
                Modifier
                    .zIndex(if (held == row.key) 1f else 0f)
                    .graphicsLayer {
                        translationY = if (held == row.key) pulled else 0f
                        alpha = if (i < playback.index) 0.5f else 1f
                    }
                    .semantics {
                        if (i != playback.index && !graph.together.guest) {
                            customActions = listOf(CustomAccessibilityAction(remove) { playback.remove(row); true })
                        }
                    },
                detail = row.addedBy?.let { stringResource(R.string.together_added_by, it) } ?: row.track.artistLine,
                inset = 0.dp,
                end = if (graph.together.guest) ({}) else ({
                    if (i != playback.index) IconAction(R.drawable.ic_x, remove, tint = palette.dim, iconSize = 18.dp, size = 44.dp) { playback.remove(row) }
                    Box(
                        Modifier.size(44.dp).pointerInput(Unit) {
                            detectDragGestures(
                                onDragStart = { held = latest.key; pulled = 0f },
                                onDragEnd = { held = null },
                                onDragCancel = { held = null },
                            ) { change, by -> change.consume(); drag(latest, by.y) }
                        },
                        Alignment.Center,
                    ) { Glyph(R.drawable.ic_grip_vertical, tint = palette.dim, size = 20.dp) }
                }),
            ) { playback.jump(i) }
        }
    }
}

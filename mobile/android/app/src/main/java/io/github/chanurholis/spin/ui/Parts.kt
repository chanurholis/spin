package io.github.chanurholis.spin.ui

import androidx.annotation.DrawableRes
import androidx.compose.animation.core.withInfiniteAnimationFrameMillis
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyHorizontalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.MotionDurationScale
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil3.compose.AsyncImage
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.theme.CardShape
import io.github.chanurholis.spin.ui.theme.CoverShape
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.CancellationException
import uniffi.spin_core.Artwork
import uniffi.spin_core.CoreException
import uniffi.spin_core.DownloadState
import uniffi.spin_core.Shelf
import uniffi.spin_core.ShelfItems
import uniffi.spin_core.Tile
import uniffi.spin_core.TileTarget
import uniffi.spin_core.Track

@Composable
fun Glyph(@DrawableRes icon: Int, modifier: Modifier = Modifier, tint: Color = palette.ink, size: Dp = 22.dp) =
    Icon(painterResource(icon), null, modifier.size(size), tint)

/** A round icon button, 48 across for a finger. */
@Composable
fun IconAction(
    @DrawableRes icon: Int,
    label: String,
    modifier: Modifier = Modifier,
    tint: Color = palette.ink,
    size: Dp = 48.dp,
    iconSize: Dp = 22.dp,
    fill: Color = Color.Transparent,
    enabled: Boolean = true,
    state: String? = null,
    onClick: () -> Unit,
) {
    Box(
        modifier
            .size(size)
            .clip(CircleShape)
            .background(fill)
            .clickable(enabled = enabled, onClickLabel = null, role = Role.Button, onClick = onClick)
            .semantics {
                contentDescription = label
                state?.let { stateDescription = it }
            },
        Alignment.Center,
    ) {
        Glyph(icon, tint = if (enabled) tint else tint.copy(alpha = 0.35f), size = iconSize)
    }
}

/** A cover: a rounded square, or a circle for a person. */
@Composable
fun Cover(url: String?, modifier: Modifier = Modifier, shape: Shape = CoverShape, boxed: Boolean = false, @DrawableRes blank: Int = R.drawable.ic_music) {
    Box(modifier.aspectRatio(1f).clip(shape).background(palette.raised), Alignment.Center) {
        if (url == null) {
            Glyph(blank, tint = palette.dim)
        } else {
            // A video's still has black bars above and below: grown past the square, they're cut off.
            val grown = if (boxed) Modifier.graphicsLayer { scaleX = 4f / 3f; scaleY = 4f / 3f } else Modifier
            AsyncImage(url, null, Modifier.fillMaxSize().then(grown), contentScale = ContentScale.Crop)
        }
    }
}

@Composable
fun Cover(art: Artwork, modifier: Modifier = Modifier, shape: Shape = CoverShape) = Cover(art.medium ?: art.small, modifier, shape, art.boxed)

/** A record with the cover as its label, turning at 33⅓ while `spinning`. */
@Composable
fun Record(url: String?, spinning: Boolean, modifier: Modifier = Modifier, boxed: Boolean = false) {
    var turn by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(spinning) {
        // It stands still where the phone's animations are turned off.
        if (!spinning || coroutineContext[MotionDurationScale]?.scaleFactor == 0f) return@LaunchedEffect
        var last = 0L
        while (true) withInfiniteAnimationFrameMillis { now ->
            if (last != 0L) turn = (turn + (now - last) * 0.2f) % 360f
            last = now
        }
    }
    Box(
        modifier
            .aspectRatio(1f)
            .graphicsLayer { rotationZ = turn }
            .clip(CircleShape)
            .drawWithContent {
                val r = size.minDimension / 2
                drawCircle(Color(0xFF101013))
                var groove = r * 0.52f
                while (groove < r * 0.96f) {
                    drawCircle(Color.White.copy(alpha = 0.05f), groove, style = Stroke(0.7.dp.toPx()))
                    groove += 2.6.dp.toPx()
                }
                // The light doesn't turn with the record.
                rotate(-turn) {
                    drawArc(Color.White.copy(alpha = 0.07f), -145f, 26f, true)
                    drawArc(Color.White.copy(alpha = 0.07f), 35f, 26f, true)
                }
                drawContent()
                drawCircle(Color(0xFFD9D8D6), r * 0.05f, Offset(size.width / 2, size.height / 2))
            },
        Alignment.Center,
    ) {
        Cover(url, Modifier.fillMaxSize(0.46f), CircleShape, boxed)
    }
}

@Composable
fun Line(text: String, style: TextStyle, modifier: Modifier = Modifier, color: Color = palette.ink, align: TextAlign? = null) =
    Text(text, modifier, color, style = style, maxLines = 1, overflow = TextOverflow.Ellipsis, textAlign = align)

@Composable
fun ShelfTitle(text: String, modifier: Modifier = Modifier, onAll: (() -> Unit)? = null) {
    val gutter = LocalFrame.current.gutter
    Row(modifier.fillMaxWidth().padding(start = gutter, end = 6.dp, top = 18.dp, bottom = 6.dp).heightIn(min = 40.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(text, Modifier.weight(1f).semantics { heading() }, palette.ink, style = Type.shelf, maxLines = 2, overflow = TextOverflow.Ellipsis)
        if (onAll != null) TextAction(stringResource(R.string.show_all), onClick = onAll)
    }
}

@Composable
fun TextAction(text: String, modifier: Modifier = Modifier, color: Color = palette.redText, onClick: () -> Unit) {
    Box(modifier.heightIn(min = 48.dp).clip(CircleShape).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 12.dp), Alignment.Center) {
        Text(text, color = color, style = Type.name)
    }
}

/** A pill with words. `main` is the page's one red button. */
@Composable
fun Pill(text: String, modifier: Modifier = Modifier, @DrawableRes icon: Int? = null, main: Boolean = false, enabled: Boolean = true, height: Dp = 48.dp, onClick: () -> Unit) {
    val ink = (if (main) palette.onRed else palette.ink).copy(alpha = if (enabled) 1f else 0.4f)
    Row(
        modifier
            .heightIn(min = height)
            .clip(CircleShape)
            .background(if (main) palette.red.copy(alpha = if (enabled) 1f else 0.4f) else palette.raised)
            .clickable(enabled, role = Role.Button, onClick = onClick)
            .padding(horizontal = 20.dp),
        Arrangement.spacedBy(9.dp, Alignment.CenterHorizontally),
        Alignment.CenterVertically,
    ) {
        if (icon != null) Glyph(icon, tint = ink, size = 19.dp)
        Text(text, color = ink, style = Type.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

data class Chip(val text: String, val on: Boolean, val onClick: () -> Unit)

@Composable
fun Chips(chips: List<Chip>, modifier: Modifier = Modifier) {
    LazyRow(modifier.fillMaxWidth(), contentPadding = PaddingValues(horizontal = LocalFrame.current.gutter, vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        items(chips) { chip ->
            Box(
                Modifier
                    .heightIn(min = 40.dp)
                    .clip(RoundedCornerShape(9.dp))
                    .background(if (chip.on) palette.ink else palette.raised)
                    .selectable(chip.on, role = Role.Tab, onClick = chip.onClick)
                    .padding(horizontal = 15.dp),
                Alignment.Center,
            ) {
                Text(chip.text, color = if (chip.on) palette.ground else palette.ink, style = Type.small)
            }
        }
    }
}

/** A page's title, with room for its buttons. */
@Composable
fun PageHead(title: String, modifier: Modifier = Modifier, back: Boolean = false, actions: @Composable RowScope.() -> Unit = {}) {
    val nav = LocalNav.current
    Row(
        modifier.fillMaxWidth().padding(start = if (back) 4.dp else LocalFrame.current.gutter, end = 6.dp).heightIn(min = 56.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (back) IconAction(R.drawable.ic_chevron_left, stringResource(R.string.back)) { nav.back() }
        Text(title, Modifier.weight(1f).semantics { heading() }, palette.ink, style = Type.page, maxLines = 1, overflow = TextOverflow.Ellipsis)
        actions()
    }
}

/** A song in a list. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun SongRow(
    track: Track,
    modifier: Modifier = Modifier,
    number: Int? = null,
    detail: String = track.artistLine,
    inset: Dp = LocalFrame.current.gutter,
    onMore: (() -> Unit)? = null,
    end: (@Composable () -> Unit)? = null,
    onClick: () -> Unit,
) {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val on = graph.playback.current?.id == track.id
    val more = onMore ?: { nav.sheet = Sheet.Song(track) }
    Row(
        modifier
            .fillMaxWidth()
            .combinedClickable(onClick = onClick, onLongClick = more)
            .padding(start = inset, end = 4.dp)
            .heightIn(min = 60.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        when {
            on -> Record(track.artwork.small, graph.playback.playing, Modifier.size(if (number != null) 32.dp else 48.dp), track.artwork.boxed)
            number != null -> Text("$number", Modifier.width(32.dp), palette.dim, style = Type.body, textAlign = TextAlign.Center)
            else -> Cover(track.artwork.small, Modifier.size(48.dp), RoundedCornerShape(6.dp), track.artwork.boxed)
        }
        Column(Modifier.weight(1f).padding(vertical = 6.dp)) {
            Line(track.title, Type.name, color = if (on) palette.redText else palette.ink)
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                if (track.explicit) ExplicitMark()
                if (graph.downloads[track.id]?.state == DownloadState.DONE) {
                    Icon(painterResource(R.drawable.ic_circle_check), stringResource(R.string.downloaded), Modifier.size(13.dp), palette.dim)
                }
                Line(detail, Type.small, color = palette.dim)
            }
        }
        if (end != null) end() else IconAction(R.drawable.ic_ellipsis_vertical, stringResource(R.string.more), tint = palette.dim, onClick = more)
    }
}

@Composable
private fun ExplicitMark() {
    val label = stringResource(R.string.explicit)
    Box(Modifier.size(14.dp).clip(RoundedCornerShape(3.dp)).background(palette.dim).semantics { contentDescription = label }, Alignment.Center) {
        Text("E", color = palette.ground, style = Type.small.copy(fontSize = 9.sp, lineHeight = 10.sp))
    }
}

/** An album, playlist, artist or song as a card. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun TileCard(tile: Tile, modifier: Modifier = Modifier) {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val song = (tile.target as? TileTarget.Song)?.track
    Column(
        modifier
            .clip(CardShape)
            .combinedClickable(
                onClick = { if (song != null) graph.playback.playRadio(song) else nav.open(tile.target) },
                onLongClick = { if (song != null) nav.sheet = Sheet.Song(song) },
            ),
        horizontalAlignment = if (tile.round) Alignment.CenterHorizontally else Alignment.Start,
    ) {
        Cover(tile.artwork, Modifier.fillMaxWidth(), if (tile.round) CircleShape else CoverShape)
        Spacer(Modifier.height(8.dp))
        Line(tile.title, Type.name)
        if (tile.subtitle.isNotBlank()) Line(tile.subtitle, Type.small, color = palette.dim)
        Spacer(Modifier.height(4.dp))
    }
}

@Composable
fun TileRow(tiles: List<Tile>) {
    val frame = LocalFrame.current
    LazyRow(contentPadding = PaddingValues(horizontal = frame.gutter), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        items(tiles) { TileCard(it, Modifier.width(frame.card)) }
    }
}

/** Songs four to a column, to be swiped through. */
@Composable
fun SongColumns(tracks: List<Track>) {
    val graph = LocalGraph.current
    val frame = LocalFrame.current
    val lines = minOf(4, tracks.size)
    val wide = if (frame.compact) frame.width * 0.88f else 340.dp
    LazyHorizontalGrid(GridCells.Fixed(lines), Modifier.height(62.dp * lines), contentPadding = PaddingValues(end = frame.gutter)) {
        items(tracks) { track -> SongRow(track, Modifier.width(wide)) { graph.playback.playRadio(track) } }
    }
}

@Composable
fun ShelfView(shelf: Shelf) {
    Column {
        ShelfTitle(shelf.title)
        when (val items = shelf.items) {
            is ShelfItems.Tiles -> TileRow(items.tiles)
            is ShelfItems.Songs -> SongColumns(items.tracks)
        }
    }
}

@Composable
fun Spinner(modifier: Modifier = Modifier) = Box(modifier.fillMaxWidth().padding(28.dp), Alignment.Center) {
    CircularProgressIndicator(Modifier.size(28.dp), palette.redText, 2.5.dp)
}

/** Something to say in the middle of a page, and what can be done about it. */
@Composable
fun Notice(title: String?, text: String?, modifier: Modifier = Modifier, @DrawableRes icon: Int = R.drawable.ic_music, action: Pair<String, () -> Unit>? = null) {
    Column(modifier.fillMaxWidth().padding(horizontal = 32.dp, vertical = 48.dp), Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally) {
        Glyph(icon, tint = palette.dim, size = 34.dp)
        if (title != null) Text(title, color = palette.ink, style = Type.shelf, textAlign = TextAlign.Center)
        if (text != null) Text(text, color = palette.dim, style = Type.body, textAlign = TextAlign.Center)
        if (action != null) Pill(action.first, Modifier.padding(top = 8.dp), onClick = action.second)
    }
}

@Composable
fun Problem(problem: CoreException, modifier: Modifier = Modifier, retry: () -> Unit) {
    val nav = LocalNav.current
    when (problem) {
        is CoreException.Offline -> Column(modifier) {
            Notice(stringResource(R.string.offline_title), stringResource(R.string.offline_text), icon = R.drawable.ic_cloud_off, action = stringResource(R.string.offline_open) to { nav.open(Page.Downloads) })
            TextAction(stringResource(R.string.retry), Modifier.align(Alignment.CenterHorizontally), onClick = retry)
        }
        is CoreException.SignInNeeded -> Notice(null, stringResource(R.string.sign_in_needed), modifier, R.drawable.ic_circle_user, stringResource(R.string.sign_in) to { nav.open(Page.SignIn) })
        is CoreException.Failed -> Notice(stringResource(R.string.failed_title), problem.reason, modifier, R.drawable.ic_triangle_alert, stringResource(R.string.retry) to retry)
    }
}

/** What a page loads, and how that went. */
class Loaded<T : Any>(private val reload: () -> Unit) {
    var value by mutableStateOf<T?>(null)
    var problem by mutableStateOf<CoreException?>(null)

    fun retry() {
        problem = null
        reload()
    }
}

/**
 * Loads a page's content once, and keeps it in `Graph.pages` so that coming back to the
 * page shows it at once.
 */
@Composable
fun <T : Any> loaded(key: String, load: suspend () -> T): Loaded<T> {
    val graph = LocalGraph.current
    val version = graph.account.version
    var round by remember(key, version) { mutableIntStateOf(0) }
    val state = remember(key, version) {
        @Suppress("UNCHECKED_CAST")
        Loaded<T> { round++ }.apply { value = graph.pages[key] as T? }
    }
    LaunchedEffect(state, round) {
        if (state.value != null) return@LaunchedEffect
        try {
            state.value = load().also { graph.pages[key] = it }
        } catch (e: CancellationException) {
            throw e
        } catch (e: CoreException) {
            state.problem = e
        }
    }
    return state
}

/** The page once it's there; before that, that it's coming or why it isn't. */
@Composable
fun <T : Any> Loaded<T>.Show(modifier: Modifier = Modifier, content: @Composable (T) -> Unit) {
    val value = value
    val problem = problem
    when {
        value != null -> content(value)
        problem != null -> Problem(problem, modifier, ::retry)
        else -> Spinner(modifier)
    }
}

/** A row of a settings card. */
@Composable
fun SettingRow(
    title: String,
    modifier: Modifier = Modifier,
    detail: String? = null,
    @DrawableRes icon: Int? = null,
    onClick: (() -> Unit)? = null,
    end: @Composable () -> Unit = { if (onClick != null) Glyph(R.drawable.ic_chevron_right, tint = palette.dim, size = 20.dp) },
) {
    Row(
        modifier
            .fillMaxWidth()
            .then(if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier)
            .heightIn(min = 56.dp)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        if (icon != null) Glyph(icon, tint = palette.dim, size = 20.dp)
        Column(Modifier.weight(1f)) {
            Text(title, color = palette.ink, style = Type.body)
            if (detail != null) Text(detail, color = palette.dim, style = Type.small)
        }
        end()
    }
}

@Composable
fun SwitchRow(title: String, on: Boolean, modifier: Modifier = Modifier, detail: String? = null, onChange: (Boolean) -> Unit) {
    SettingRow(title, modifier.toggleable(on, role = Role.Switch, onValueChange = onChange), detail) {
        Switch(
            on,
            null,
            colors = SwitchDefaults.colors(
                checkedTrackColor = palette.red,
                checkedThumbColor = Color.White,
                uncheckedTrackColor = palette.raised,
                uncheckedThumbColor = palette.dim,
                uncheckedBorderColor = palette.line,
            ),
        )
    }
}

/** Rows that belong together. */
@Composable
fun SettingCard(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    Column(modifier.fillMaxWidth().padding(horizontal = LocalFrame.current.gutter).clip(CardShape).background(palette.surface)) { content() }
}

/** `1234567` as `1.2M`, in the phone's language. */
fun short(count: ULong): String =
    android.icu.text.CompactDecimalFormat.getInstance(java.util.Locale.getDefault(), android.icu.text.CompactDecimalFormat.CompactStyle.SHORT).format(count.toLong())

/** `3:38`. */
fun clock(ms: Long): String {
    val s = ms.coerceAtLeast(0) / 1000
    return if (s >= 3600) "%d:%02d:%02d".format(s / 3600, s / 60 % 60, s % 60) else "%d:%02d".format(s / 60, s % 60)
}

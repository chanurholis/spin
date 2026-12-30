package io.github.chanurholis.spin.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import coil3.compose.AsyncImage
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.Chip
import io.github.chanurholis.spin.ui.Chips
import io.github.chanurholis.spin.ui.IconAction
import io.github.chanurholis.spin.ui.Line
import io.github.chanurholis.spin.ui.LocalFrame
import io.github.chanurholis.spin.ui.LocalNav
import io.github.chanurholis.spin.ui.Notice
import io.github.chanurholis.spin.ui.Page
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.ShelfTitle
import io.github.chanurholis.spin.ui.ShelfView
import io.github.chanurholis.spin.ui.Show
import io.github.chanurholis.spin.ui.Spinner
import io.github.chanurholis.spin.ui.TileCard
import io.github.chanurholis.spin.ui.loaded
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filter
import uniffi.spin_core.BandcampFormat
import uniffi.spin_core.BandcampList
import uniffi.spin_core.CoreException
import uniffi.spin_core.HomeFeed
import uniffi.spin_core.MoodShelf
import uniffi.spin_core.Shelf
import uniffi.spin_core.Tile
import uniffi.spin_core.TilePage

/** Which side of the app shows, as a button that goes to the other. */
@Composable
fun SourceSwitch() {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val bandcamp = graph.settings.bandcamp
    val label = stringResource(R.string.switch_source, stringResource(if (bandcamp) R.string.source_youtube else R.string.source_bandcamp))
    val blue = palette.bandcamp
    Box(
        Modifier
            .size(48.dp)
            .clip(CircleShape)
            .clickable {
                graph.settings.bandcamp = !bandcamp
                nav.go(nav.tab)
            }
            .semantics { contentDescription = label },
        Alignment.Center,
    ) {
        Box(
            Modifier.size(32.dp).clip(CircleShape).background(if (bandcamp) palette.raised else Color(0xFFFF0033)).drawBehind {
                val shape = Path().apply {
                    if (bandcamp) {
                        moveTo(size.width * 0.36f, size.height * 0.36f)
                        lineTo(size.width * 0.80f, size.height * 0.36f)
                        lineTo(size.width * 0.64f, size.height * 0.64f)
                        lineTo(size.width * 0.20f, size.height * 0.64f)
                    } else {
                        moveTo(size.width * 0.40f, size.height * 0.32f)
                        lineTo(size.width * 0.70f, size.height * 0.50f)
                        lineTo(size.width * 0.40f, size.height * 0.68f)
                    }
                    close()
                }
                drawPath(shape, if (bandcamp) blue else Color.White)
            },
        )
    }
}

@Composable
fun AccountButton() {
    val account = LocalGraph.current.account
    val nav = LocalNav.current
    val photo = account.info?.photo
    val label = stringResource(R.string.settings_account)
    if (photo == null) {
        IconAction(R.drawable.ic_circle_user, label) { nav.open(Page.Settings) }
    } else {
        Box(Modifier.size(48.dp).clip(CircleShape).clickable { nav.open(Page.Settings) }.semantics { contentDescription = label }, Alignment.Center) {
            AsyncImage(photo, null, Modifier.size(30.dp).clip(CircleShape))
        }
    }
}

@Composable
fun HomePage() = if (LocalGraph.current.settings.bandcamp) BandcampHome() else YouTubeHome()

@Composable
private fun YouTubeHome() {
    val graph = LocalGraph.current
    var picked by rememberSaveable { mutableStateOf<String?>(null) }
    val videos = graph.settings.videos
    val key = "home:$picked:$videos"
    val page = loaded(key) { graph.core.home(picked, videos) }
    val list = rememberLazyListState()
    // More shelves as the end comes near.
    val latest by rememberUpdatedState(page.value)
    LaunchedEffect(page) {
        snapshotFlow { list.layoutInfo.run { totalItemsCount > 0 && (visibleItemsInfo.lastOrNull()?.index ?: 0) >= totalItemsCount - 3 } to latest?.next }
            .distinctUntilChanged()
            .filter { (near, next) -> near && next != null }
            .collect {
                val feed = page.value ?: return@collect
                val more = try {
                    graph.core.homeMore(feed.next ?: return@collect, videos)
                } catch (_: CoreException) {
                    HomeFeed(emptyList(), emptyList(), null)
                }
                page.value = feed.copy(shelves = feed.shelves + more.shelves, next = more.next).also { graph.pages[key] = it }
            }
    }
    LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(bottom = 24.dp)) {
        item {
            PageHead(stringResource(R.string.nav_home)) {
                SourceSwitch()
                AccountButton()
            }
        }
        val feed = page.value
        if (feed == null) {
            item { page.Show { } }
            return@LazyColumn
        }
        if (feed.chips.isNotEmpty()) item {
            Chips(feed.chips.map { chip -> Chip(chip.title, chip.selected || chip.params != null && chip.params == picked) { picked = if (picked == chip.params) null else chip.params } })
        }
        items(feed.shelves) { ShelfView(it) }
        if (feed.next != null) item { Spinner() }
    }
}

private val formats = listOf(
    BandcampFormat.ALL to R.string.bandcamp_all,
    BandcampFormat.DIGITAL to R.string.bandcamp_digital,
    BandcampFormat.VINYL to R.string.bandcamp_vinyl,
    BandcampFormat.CD to R.string.bandcamp_cd,
    BandcampFormat.CASSETTE to R.string.bandcamp_cassette,
)

@Composable
private fun BandcampHome() {
    var format by rememberSaveable { mutableStateOf<BandcampFormat?>(BandcampFormat.ALL) }
    val list = format?.let { BandcampList.Discover(it) } ?: BandcampList.Radio
    BandcampTiles(list) {
        span {
            PageHead(stringResource(R.string.source_bandcamp)) {
                SourceSwitch()
                AccountButton()
            }
        }
        span {
            Chips(
                formats.map { (f, name) -> Chip(stringResource(name), f == format) { format = f } } +
                    Chip(stringResource(R.string.bandcamp_radio), format == null) { format = null },
                Modifier.padding(bottom = 10.dp),
            )
        }
    }
}

/** An item across the whole grid. */
fun LazyGridScope.span(content: @Composable () -> Unit) = item(span = { GridItemSpan(maxLineSpan) }) { content() }

/** A grid of cards under whatever `top` puts there. */
@Composable
fun TileGrid(tiles: List<Tile>, state: LazyGridState = rememberLazyGridState(), end: LazyGridScope.() -> Unit = {}, top: LazyGridScope.() -> Unit) {
    val frame = LocalFrame.current
    // The page's edge is the cards' own padding, so that a title goes the whole way across.
    val side = 7.dp
    LazyVerticalGrid(
        GridCells.Adaptive(if (frame.compact) 156.dp else 172.dp),
        Modifier.fillMaxSize(),
        state,
        PaddingValues(bottom = 24.dp),
    ) {
        top()
        items(tiles) { TileCard(it, Modifier.padding(horizontal = side, vertical = 7.dp).padding(horizontal = (frame.gutter - side) / 2)) }
        end()
    }
}

/** A Bandcamp list: a page at a time, for as long as it's scrolled. */
@Composable
fun BandcampTiles(list: BandcampList, top: LazyGridScope.() -> Unit) {
    val graph = LocalGraph.current
    val key = "bandcamp:$list"
    val page = loaded(key) { graph.core.bandcamp(list, null) }
    val state = rememberLazyGridState()
    LaunchedEffect(page) {
        snapshotFlow { state.layoutInfo.run { totalItemsCount > 0 && (visibleItemsInfo.lastOrNull()?.index ?: 0) >= totalItemsCount - 6 } to page.value?.next }
            .distinctUntilChanged()
            .filter { (near, next) -> near && next != null }
            .collect {
                val have = page.value ?: return@collect
                val more = try {
                    graph.core.bandcamp(list, have.next)
                } catch (_: CoreException) {
                    TilePage(null, emptyList(), null)
                }
                page.value = have.copy(tiles = have.tiles + more.tiles, next = more.next).also { graph.pages[key] = it }
            }
    }
    val now = page.value
    TileGrid(
        now?.tiles.orEmpty(),
        state,
        end = {
            if (now == null) span { page.Show { } }
            else if (now.next != null) span { Spinner() }
            else if (now.tiles.isEmpty()) span { Notice(null, stringResource(R.string.empty)) }
        },
        top = top,
    )
}

/** The moods, a colored edge each. */
fun LazyGridScope.moods(shelves: List<MoodShelf>) {
    shelves.forEach { shelf ->
        span { ShelfTitle(shelf.title) }
        items(shelf.moods) { mood ->
            val nav = LocalNav.current
            val edge = Color(mood.color.toLong() or 0xFF000000)
            Box(
                Modifier
                    .padding(horizontal = 8.dp, vertical = 5.dp)
                    .fillMaxWidth()
                    .height(56.dp)
                    .clip(RoundedCornerShape(10.dp))
                    .background(palette.surface)
                    .drawBehind { drawRect(edge, size = Size(6.dp.toPx(), size.height)) }
                    .clickable { nav.open(Page.Mood(mood.title, mood.params)) }
                    .padding(start = 18.dp, end = 10.dp),
                Alignment.CenterStart,
            ) { Line(mood.title, Type.name) }
        }
    }
}

@Composable
fun MoodPage(page: Page.Mood) {
    val graph = LocalGraph.current
    Shelves("mood:${page.params}", page.title) { graph.core.mood(page.params) }
}

@Composable
fun RelatedPage(song: String) {
    val graph = LocalGraph.current
    Shelves("related:$song", stringResource(R.string.related)) { graph.core.related(song) }
}

@Composable
private fun Shelves(key: String, title: String, load: suspend () -> List<Shelf>) {
    val page = loaded(key, load)
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
        item { PageHead(title, back = true) }
        val shelves = page.value
        if (shelves == null) item { page.Show { } } else items(shelves) { ShelfView(it) }
    }
}

@Composable
fun ReleasesPage(page: Page.Releases) {
    val graph = LocalGraph.current
    val key = page.key
    val first = loaded(key) { graph.core.artistReleases(page.artist, page.from) }
    val state = rememberLazyGridState()
    LaunchedEffect(first) {
        snapshotFlow { state.layoutInfo.run { totalItemsCount > 0 && (visibleItemsInfo.lastOrNull()?.index ?: 0) >= totalItemsCount - 6 } to first.value?.more }
            .distinctUntilChanged()
            .filter { (near, more) -> near && more?.next != null }
            .collect {
                val have = first.value ?: return@collect
                val more = try {
                    graph.core.artistReleases(page.artist, have.more ?: return@collect)
                } catch (_: CoreException) {
                    null
                }
                first.value = have.copy(tiles = have.tiles + more?.tiles.orEmpty(), more = more?.more).also { graph.pages[key] = it }
            }
    }
    TileGrid(first.value?.tiles.orEmpty(), state, end = { if (first.value == null) span { first.Show { } } }) {
        span { PageHead(page.title, back = true) }
    }
}

package io.github.chanurholis.spin.ui.pages

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.Chip
import io.github.chanurholis.spin.ui.Chips
import io.github.chanurholis.spin.ui.Cover
import io.github.chanurholis.spin.ui.Glyph
import io.github.chanurholis.spin.ui.IconAction
import io.github.chanurholis.spin.ui.Line
import io.github.chanurholis.spin.ui.LocalFrame
import io.github.chanurholis.spin.ui.LocalNav
import io.github.chanurholis.spin.ui.Notice
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.Sheet
import io.github.chanurholis.spin.ui.ShelfTitle
import io.github.chanurholis.spin.ui.Show
import io.github.chanurholis.spin.ui.SongColumns
import io.github.chanurholis.spin.ui.SongRow
import io.github.chanurholis.spin.ui.Spinner
import io.github.chanurholis.spin.ui.TextAction
import io.github.chanurholis.spin.ui.TileRow
import io.github.chanurholis.spin.ui.loaded
import io.github.chanurholis.spin.ui.theme.CoverShape
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.delay
import uniffi.spin_core.BandcampList
import uniffi.spin_core.CoreException
import uniffi.spin_core.SearchHints
import uniffi.spin_core.SearchKind
import uniffi.spin_core.SearchPage
import uniffi.spin_core.Tile
import uniffi.spin_core.TileTarget
import uniffi.spin_core.bandcampGenres

/** Search, and to explore while nothing is searched for. */
@Composable
fun SearchPageView() {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val focus = LocalFocusManager.current
    var typed by rememberSaveable { mutableStateOf("") }
    var query by rememberSaveable { mutableStateOf("") }
    var typing by remember { mutableStateOf(false) }
    val bandcamp = graph.settings.bandcamp

    fun search(text: String) {
        typed = text
        query = text.trim()
        focus.clearFocus()
    }
    BackHandler(typing || query.isNotEmpty()) {
        typed = ""
        query = ""
        focus.clearFocus()
    }
    Column(Modifier.fillMaxSize()) {
        if (!typing && !LocalFrame.current.short) {
            PageHead(stringResource(R.string.nav_search)) {
                SourceSwitch()
                AccountButton()
            }
        }
        SearchField(typed, bandcamp, { typed = it }, { typing = it }, { search(typed) }) {
            typed = ""
            query = ""
        }
        Box(Modifier.weight(1f)) {
            when {
                typing && !bandcamp -> Hints(typed, ::search)
                query.isEmpty() -> if (bandcamp) Genres() else Explore()
                bandcamp -> BandcampTiles(BandcampList.Search(query)) { }
                else -> Results(query, ::search)
            }
        }
    }
}

@Composable
private fun SearchField(text: String, bandcamp: Boolean, onChange: (String) -> Unit, onFocus: (Boolean) -> Unit, onSearch: () -> Unit, onClear: () -> Unit) {
    val nav = LocalNav.current
    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = LocalFrame.current.gutter, vertical = 6.dp)
            .height(48.dp)
            .clip(CircleShape)
            .background(palette.raised)
            .padding(start = 16.dp),
        Arrangement.spacedBy(10.dp),
        Alignment.CenterVertically,
    ) {
        Glyph(R.drawable.ic_search, tint = palette.dim, size = 20.dp)
        BasicTextField(
            text,
            onChange,
            Modifier.weight(1f).onFocusChanged { onFocus(it.isFocused) },
            textStyle = Type.body.copy(color = palette.ink),
            singleLine = true,
            cursorBrush = SolidColor(palette.redText),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = { onSearch() }),
        ) { field ->
            Box(contentAlignment = Alignment.CenterStart) {
                if (text.isEmpty()) Line(stringResource(if (bandcamp) R.string.search_hint_bandcamp else R.string.search_hint), Type.body, color = palette.dim)
                field()
            }
        }
        if (text.isNotEmpty()) {
            IconAction(R.drawable.ic_x, stringResource(R.string.close), iconSize = 20.dp, onClick = onClear)
        } else {
            IconAction(R.drawable.ic_mic, stringResource(R.string.recognize), iconSize = 20.dp) { nav.sheet = Sheet.Recognize }
        }
    }
}

@Composable
private fun Hints(typed: String, search: (String) -> Unit) {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    var found by remember { mutableStateOf<SearchHints?>(null) }
    LaunchedEffect(typed) {
        // Not for every letter of a word typed quickly.
        delay(180)
        found = try {
            graph.core.searchHints(typed)
        } catch (_: CoreException) {
            null
        }
    }
    LazyColumn(Modifier.fillMaxSize()) {
        items(found?.hints.orEmpty()) { hint ->
            Row(
                Modifier.fillMaxWidth().clickable { search(hint.text) }.heightIn(min = 52.dp).padding(horizontal = LocalFrame.current.gutter),
                Arrangement.spacedBy(14.dp),
                Alignment.CenterVertically,
            ) {
                Glyph(if (hint.past) R.drawable.ic_history else R.drawable.ic_search, tint = palette.dim, size = 20.dp)
                Line(hint.text, Type.body)
            }
        }
        items(found?.tiles.orEmpty()) { tile -> TileLine(tile) { nav.open(tile.target) } }
    }
}

/** A tile as a row: a hint, the top result. */
@Composable
private fun TileLine(tile: Tile, big: Boolean = false, open: () -> Unit) {
    val graph = LocalGraph.current
    val song = (tile.target as? TileTarget.Song)?.track
    Row(
        Modifier
            .fillMaxWidth()
            .clickable { if (song != null) graph.playback.playRadio(song) else open() }
            .padding(horizontal = LocalFrame.current.gutter, vertical = 7.dp),
        Arrangement.spacedBy(14.dp),
        Alignment.CenterVertically,
    ) {
        Cover(tile.artwork, Modifier.size(if (big) 84.dp else 46.dp), if (tile.round) CircleShape else CoverShape)
        Column(Modifier.weight(1f)) {
            Line(tile.title, if (big) Type.shelf else Type.name)
            Line(tile.subtitle, Type.small, color = palette.dim)
        }
    }
}

@Composable
private fun Explore() {
    val graph = LocalGraph.current
    val page = loaded("explore") { graph.core.explore() }
    TileGrid(emptyList(), end = { if (page.value == null) span { page.Show { } } }) {
        val explore = page.value ?: return@TileGrid
        if (explore.newAlbums.isNotEmpty()) span {
            Column {
                ShelfTitle(stringResource(R.string.explore_new))
                TileRow(explore.newAlbums.take(30))
            }
        }
        moods(explore.moods)
        if (explore.charts.isNotEmpty()) span {
            Column {
                ShelfTitle(stringResource(R.string.explore_charts))
                TileRow(explore.charts)
            }
        }
        if (explore.top.isNotEmpty()) span {
            Column {
                ShelfTitle(stringResource(R.string.artist_top))
                SongColumns(explore.top)
            }
        }
    }
}

@Composable
private fun Genres() {
    val genres = remember { bandcampGenres() }
    var picked by rememberSaveable { mutableStateOf(genres.first().code) }
    BandcampTiles(BandcampList.Genre(picked)) {
        span { Chips(genres.map { Chip(it.name, it.code == picked) { picked = it.code } }, Modifier.padding(bottom = 10.dp)) }
    }
}

@Composable
private fun Results(query: String, search: (String) -> Unit) {
    var kind by rememberSaveable(query) { mutableStateOf<SearchKind?>(null) }
    val kinds = listOf(
        SearchKind.SONGS to R.string.songs,
        SearchKind.ALBUMS to R.string.albums,
        SearchKind.ARTISTS to R.string.artists,
        SearchKind.PLAYLISTS to R.string.playlists,
        SearchKind.VIDEOS to R.string.videos,
    )
    Column(Modifier.fillMaxSize()) {
        Chips(listOf(Chip(stringResource(R.string.all), kind == null) { kind = null }) + kinds.map { (k, name) -> Chip(stringResource(name), k == kind) { kind = k } })
        val only = kind
        if (only == null) Overview(query, search) { kind = it } else OneKind(query, only)
    }
}

@Composable
private fun Overview(query: String, search: (String) -> Unit, show: (SearchKind) -> Unit) {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val page = loaded("search:$query") { graph.core.searchOverview(query) }
    page.Show { found ->
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
            found.showingFor?.let { item { Text(stringResource(R.string.search_showing_for, it), Modifier.padding(horizontal = LocalFrame.current.gutter, vertical = 6.dp), palette.dim, style = Type.small) } }
            found.didYouMean?.let { item { TextAction(stringResource(R.string.search_did_you_mean, it)) { search(it) } } }
            if (found.top == null && found.songs.isEmpty() && found.albums.isEmpty() && found.artists.isEmpty() && found.playlists.isEmpty()) {
                item { Notice(null, stringResource(R.string.search_none, query), icon = R.drawable.ic_search) }
            }
            found.top?.let { top ->
                item { ShelfTitle(stringResource(R.string.search_top)) }
                item { TileLine(top, big = true) { nav.open(top.target) } }
            }
            if (found.songs.isNotEmpty()) {
                item { ShelfTitle(stringResource(R.string.songs)) { show(SearchKind.SONGS) } }
                items(found.songs.take(5)) { track -> SongRow(track) { graph.playback.playRadio(track) } }
            }
            listOf(
                Triple(R.string.albums, found.albums, SearchKind.ALBUMS),
                Triple(R.string.artists, found.artists, SearchKind.ARTISTS),
                Triple(R.string.playlists, found.playlists, SearchKind.PLAYLISTS),
            ).forEach { (title, tiles, kind) ->
                if (tiles.isNotEmpty()) item {
                    Column {
                        ShelfTitle(stringResource(title)) { show(kind) }
                        TileRow(tiles)
                    }
                }
            }
        }
    }
}

@Composable
private fun OneKind(query: String, kind: SearchKind) {
    val graph = LocalGraph.current
    val key = "search:$kind:$query"
    val page = loaded(key) { graph.core.search(query, kind, null) }
    val list = rememberLazyListState()
    LaunchedEffect(page) {
        snapshotFlow { list.layoutInfo.run { totalItemsCount > 0 && (visibleItemsInfo.lastOrNull()?.index ?: 0) >= totalItemsCount - 6 } to page.value?.next }
            .collect { (near, next) ->
                val have = page.value
                if (!near || next == null || have == null) return@collect
                val more = try {
                    graph.core.search(query, kind, next)
                } catch (_: CoreException) {
                    SearchPage(emptyList(), emptyList(), null)
                }
                page.value = SearchPage(have.tracks + more.tracks, have.tiles + more.tiles, more.next).also { graph.pages[key] = it }
            }
    }
    val nav = LocalNav.current
    page.Show { found ->
        LazyColumn(Modifier.fillMaxSize(), list, PaddingValues(bottom = 24.dp)) {
            if (found.tracks.isEmpty() && found.tiles.isEmpty()) item { Notice(null, stringResource(R.string.search_none, query), icon = R.drawable.ic_search) }
            itemsIndexed(found.tracks) { _, track -> SongRow(track) { graph.playback.playRadio(track) } }
            items(found.tiles) { tile -> TileLine(tile) { nav.open(tile.target) } }
            if (found.next != null) item { Spinner() }
        }
    }
}

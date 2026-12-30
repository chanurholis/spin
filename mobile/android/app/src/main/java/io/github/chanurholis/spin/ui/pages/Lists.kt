package io.github.chanurholis.spin.ui.pages

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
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
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.AskFirst
import io.github.chanurholis.spin.ui.Chip
import io.github.chanurholis.spin.ui.Chips
import io.github.chanurholis.spin.ui.Cover
import io.github.chanurholis.spin.ui.IconAction
import io.github.chanurholis.spin.ui.LocalFrame
import io.github.chanurholis.spin.ui.LocalNav
import io.github.chanurholis.spin.ui.NewPlaylist
import io.github.chanurholis.spin.ui.Notice
import io.github.chanurholis.spin.ui.Page
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.Pill
import io.github.chanurholis.spin.ui.SettingRow
import io.github.chanurholis.spin.ui.Sheet
import io.github.chanurholis.spin.ui.Show
import io.github.chanurholis.spin.ui.SongRow
import io.github.chanurholis.spin.ui.Spinner
import io.github.chanurholis.spin.ui.Tab
import io.github.chanurholis.spin.ui.clock
import io.github.chanurholis.spin.ui.link
import io.github.chanurholis.spin.ui.loaded
import io.github.chanurholis.spin.ui.share
import io.github.chanurholis.spin.ui.theme.CoverShape
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.launch
import uniffi.spin_core.CoreException
import uniffi.spin_core.DownloadState
import uniffi.spin_core.LibraryKind
import uniffi.spin_core.ListPage
import uniffi.spin_core.ListRow
import uniffi.spin_core.Tile
import uniffi.spin_core.TileTarget
import uniffi.spin_core.Track
import uniffi.spin_core.TrackList
import uniffi.spin_core.librarySongs
import uniffi.spin_core.likedMusic

/** An album's or a playlist's page. */
@Composable
fun ListPageView(id: String, isAlbum: Boolean) {
    val graph = LocalGraph.current
    val key = "list:$id"
    val page = loaded(key) { if (isAlbum) graph.core.album(id) else graph.core.playlist(id) }
    val state = rememberLazyListState()

    /** The playlist's next songs; false when there are none. */
    suspend fun more(): Boolean {
        val have = page.value ?: return false
        val from = have.next ?: return false
        val next = try {
            graph.core.playlistMore(from)
        } catch (_: CoreException) {
            ListPage(emptyList(), null)
        }
        page.value = have.copy(rows = have.rows + next.rows, next = next.next).also { graph.pages[key] = it }
        return next.next != null
    }
    LaunchedEffect(page) {
        snapshotFlow { state.layoutInfo.run { totalItemsCount > 0 && (visibleItemsInfo.lastOrNull()?.index ?: 0) >= totalItemsCount - 12 } to page.value?.next }
            .collect { (near, next) -> if (near && next != null) more() }
    }
    LazyColumn(Modifier.fillMaxSize(), state, PaddingValues(bottom = 24.dp)) {
        item { PageHead("", back = true) }
        val list = page.value
        if (list == null) {
            item { page.Show { } }
            return@LazyColumn
        }
        item { Hero(list) { while (more()) { /* the next page */ }; page.value ?: list } }
        if (list.rows.isEmpty()) item { Notice(null, stringResource(R.string.empty)) }
        val songs = list.rows.map { it.track }
        itemsIndexed(list.rows) { i, row ->
            ListedSong(list, row, i) { graph.playback.playAll(songs, i, id) }
        }
        if (list.next != null) item { Spinner() }
    }
}

@Composable
private fun ListedSong(list: TrackList, row: ListRow, i: Int, onClick: () -> Unit) {
    val nav = LocalNav.current
    val others = row.track.artistLine != list.artists.joinToString(", ") { it.name }
    SongRow(
        row.track,
        number = if (list.isAlbum) row.track.number?.toInt() ?: (i + 1) else null,
        detail = if (list.isAlbum && !others) row.track.duration?.let { clock(it.toLong() * 1000) }.orEmpty() else row.track.artistLine,
        onMore = { nav.sheet = Sheet.Song(row.track, row.setId, list.id.takeIf { list.owned }) },
        onClick = onClick,
    )
}

/** The cover, the names and what can be done with the whole of it. */
@Composable
private fun Hero(list: TrackList, all: suspend () -> TrackList) {
    val frame = LocalFrame.current
    val art: @Composable (Modifier) -> Unit = { m -> Cover(list.artwork, m.shadow(14.dp, CoverShape)) }
    if (frame.compact) {
        Column(Modifier.fillMaxWidth().padding(horizontal = frame.gutter).padding(bottom = 14.dp), Arrangement.spacedBy(14.dp), Alignment.CenterHorizontally) {
            art(Modifier.width(minOf(frame.width * 0.62f, 260.dp)))
            HeroWords(list, TextAlign.Center)
            HeroActions(list, all)
        }
    } else {
        Row(Modifier.fillMaxWidth().padding(horizontal = frame.gutter).padding(bottom = 14.dp), Arrangement.spacedBy(24.dp), Alignment.Bottom) {
            art(Modifier.width(if (frame.short) 140.dp else 200.dp))
            Column(Modifier.weight(1f), Arrangement.spacedBy(12.dp)) {
                HeroWords(list, TextAlign.Start)
                HeroActions(list, all)
            }
        }
    }
}

@Composable
private fun HeroWords(list: TrackList, align: TextAlign) {
    val nav = LocalNav.current
    Column(horizontalAlignment = if (align == TextAlign.Center) Alignment.CenterHorizontally else Alignment.Start, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(list.title, color = palette.ink, style = Type.hero, textAlign = align)
        val artist = list.artists.firstOrNull { it.id != null }
        Text(
            list.subtitle.ifBlank { list.artists.joinToString(", ") { it.name } },
            if (artist != null) Modifier.clickable { nav.open(Page.Artist(artist.id!!)) } else Modifier,
            palette.dim,
            style = Type.body,
            textAlign = align,
        )
        list.count?.let { Text(stringResource(R.string.song_count, it.toString()), color = palette.dim, style = Type.small) }
        list.description?.takeIf { it.isNotBlank() }?.let {
            var whole by rememberSaveable { mutableStateOf(false) }
            Text(it, Modifier.clickable { whole = !whole }.padding(top = 4.dp), palette.dim, style = Type.small, maxLines = if (whole) Int.MAX_VALUE else 2, overflow = TextOverflow.Ellipsis, textAlign = align)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun HeroActions(list: TrackList, all: suspend () -> TrackList) {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val context = LocalContext.current
    val songs = list.rows.map { it.track }
    var deleting by remember { mutableStateOf(false) }
    var saved by remember(list.id) { mutableStateOf(false) }

    fun withAll(then: (List<Track>) -> Unit) {
        graph.scope.launch { then(all().rows.map { it.track }) }
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Pill(stringResource(R.string.play), icon = R.drawable.ic_play, main = true, enabled = songs.isNotEmpty()) { graph.playback.playAll(songs, 0, list.id) }
        if (list.isAlbum) {
            val record = Tile(list.title, list.subtitle, list.artwork, false, list.sevenInch, TileTarget.Album(list.id))
            Pill(stringResource(R.string.deck_put_on), icon = R.drawable.ic_disc_3) {
                nav.go(Tab.Turntable)
                graph.turntable.putOn(record)
            }
        }
        IconAction(R.drawable.ic_shuffle, stringResource(R.string.shuffle), fill = palette.raised) { withAll { graph.playback.playAll(it, 0, list.id, shuffle = true) } }
        val down = songs.isNotEmpty() && songs.all { graph.downloads[it.id]?.state == DownloadState.DONE }
        IconAction(if (down) R.drawable.ic_circle_check else R.drawable.ic_download, stringResource(if (down) R.string.downloaded else R.string.download), fill = palette.raised, enabled = !down) {
            withAll(graph.downloads::add)
        }
        IconAction(R.drawable.ic_list_music, stringResource(R.string.add_to_queue), fill = palette.raised) { withAll(graph.playback::addToQueue) }
        list.saveId?.takeIf { graph.account.signedIn && !list.owned }?.let { saveId ->
            IconAction(if (saved) R.drawable.ic_check else R.drawable.ic_plus, stringResource(if (saved) R.string.library_unsave else R.string.library_save), fill = palette.raised) {
                val on = !saved
                saved = on
                graph.scope.launch {
                    try {
                        graph.core.saveToLibrary(saveId, on)
                        LibraryKind.entries.forEach { graph.pages.remove("library:$it") }
                        graph.say(if (on) R.string.library_saved else R.string.library_removed)
                    } catch (e: CoreException) {
                        saved = !on
                        graph.say(e)
                    }
                }
            }
        }
        IconAction(R.drawable.ic_share_2, stringResource(R.string.share), fill = palette.raised) {
            share(context, if (list.isAlbum) link(list.id, "browse/") else link(list.id.removePrefix("VL"), "playlist?list="))
        }
        if (list.owned) IconAction(R.drawable.ic_trash_2, stringResource(R.string.playlist_delete), fill = palette.raised) { deleting = true }
    }
    if (deleting) AskFirst(stringResource(R.string.playlist_delete_ask, list.title), stringResource(R.string.delete), { deleting = false }) {
        deleting = false
        graph.scope.launch {
            try {
                graph.core.deletePlaylist(list.id)
                nav.back()
                graph.account.changed()
                graph.say(R.string.playlist_deleted)
            } catch (e: CoreException) {
                graph.say(e)
            }
        }
    }
}

private enum class Shown { Playlists, Albums, Artists }

@Composable
fun LibraryPage() {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    var shown by rememberSaveable { mutableStateOf(Shown.Playlists) }
    var naming by remember { mutableStateOf(false) }
    val signedIn = graph.account.signedIn
    val kind = when (shown) {
        Shown.Playlists -> LibraryKind.PLAYLISTS
        Shown.Albums -> LibraryKind.ALBUMS
        Shown.Artists -> LibraryKind.ARTISTS
    }
    val tiles = if (signedIn) loaded("library:$kind") { graph.core.library(kind) } else null
    TileGrid(
        tiles?.value.orEmpty(),
        end = {
            if (tiles == null) {
                span { Notice(null, stringResource(R.string.library_sign_in), icon = R.drawable.ic_library, action = stringResource(R.string.sign_in) to { nav.open(Page.SignIn) }) }
            } else if (tiles.value == null) {
                span { tiles.Show { } }
            } else if (tiles.value?.isEmpty() == true) {
                span { Notice(null, stringResource(R.string.empty), icon = R.drawable.ic_library) }
            }
        },
    ) {
        span {
            PageHead(stringResource(R.string.nav_library)) {
                if (signedIn) IconAction(R.drawable.ic_plus, stringResource(R.string.playlist_new)) { naming = true }
                AccountButton()
            }
        }
        span {
            Column(Modifier.padding(horizontal = LocalFrame.current.gutter - 14.dp)) {
                if (signedIn) {
                    SettingRow(stringResource(R.string.library_liked), icon = R.drawable.ic_heart, onClick = { nav.open(Page.Playlist(likedMusic())) })
                    SettingRow(stringResource(R.string.songs), icon = R.drawable.ic_music, onClick = { nav.open(Page.Playlist(librarySongs())) })
                }
                SettingRow(stringResource(R.string.library_downloads), icon = R.drawable.ic_arrow_down_to_line, onClick = { nav.open(Page.Downloads) })
                SettingRow(stringResource(R.string.library_history), icon = R.drawable.ic_history, onClick = { nav.open(Page.History) })
                SettingRow(stringResource(R.string.deck_collection), icon = R.drawable.ic_disc_3, onClick = { nav.open(Page.Collection) })
            }
        }
        if (signedIn) span {
            Chips(
                listOf(Shown.Playlists to R.string.playlists, Shown.Albums to R.string.albums, Shown.Artists to R.string.artists)
                    .map { (s, name) -> Chip(stringResource(name), s == shown) { shown = s } },
                Modifier.padding(vertical = 10.dp),
            )
        }
    }
    if (naming) NewPlaylist({ naming = false }) { name ->
        naming = false
        graph.scope.launch {
            try {
                val id = graph.core.createPlaylist(name, emptyList())
                graph.account.changed()
                nav.open(Page.Playlist(id))
            } catch (e: CoreException) {
                graph.say(e)
            }
        }
    }
}

@Composable
fun DownloadsPage() {
    val graph = LocalGraph.current
    val all = graph.downloads.all.values.toList()
    val done = all.filter { it.state == DownloadState.DONE }.map { it.track }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
        item { PageHead(stringResource(R.string.library_downloads), back = true) }
        if (all.isEmpty()) item { Notice(null, stringResource(R.string.downloads_empty), icon = R.drawable.ic_arrow_down_to_line) }
        if (done.isNotEmpty()) item {
            Row(Modifier.padding(horizontal = LocalFrame.current.gutter, vertical = 8.dp), Arrangement.spacedBy(8.dp)) {
                Pill(stringResource(R.string.play), icon = R.drawable.ic_play, main = true) { graph.playback.playAll(done) }
                Pill(stringResource(R.string.shuffle), icon = R.drawable.ic_shuffle) { graph.playback.playAll(done, shuffle = true) }
            }
        }
        itemsIndexed(all, key = { _, d -> d.track.id }) { _, d ->
            SongRow(
                d.track,
                detail = when (d.state) {
                    DownloadState.WAITING -> stringResource(R.string.download_waiting)
                    DownloadState.RUNNING -> stringResource(R.string.downloading) + " ${(d.progress * 100).toInt()}%"
                    DownloadState.FAILED -> d.reason ?: stringResource(R.string.download_failed)
                    DownloadState.DONE -> d.track.artistLine
                },
                end = {
                    if (d.state == DownloadState.FAILED) IconAction(R.drawable.ic_refresh_cw, stringResource(R.string.retry), tint = palette.dim) { graph.downloads.add(listOf(d.track)) }
                    IconAction(R.drawable.ic_trash_2, stringResource(R.string.remove_download), tint = palette.dim) { graph.downloads.remove(d.track.id) }
                },
            ) { if (d.state == DownloadState.DONE) graph.playback.playAll(done, done.indexOf(d.track)) }
        }
    }
}

/** The account's history, or this phone's own while signed out. */
@Composable
fun HistoryPage() {
    val graph = LocalGraph.current
    val signedIn = graph.account.signedIn
    var cleared by remember { mutableStateOf(false) }
    // Not kept: it's another list after every song.
    val page = loaded("history") { if (signedIn) graph.core.history() else graph.core.localHistory() }
    LaunchedEffect(page.value) { graph.pages.remove("history") }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
        item {
            PageHead(stringResource(R.string.library_history), back = true) {
                if (!signedIn && page.value?.isEmpty() == false && !cleared) {
                    IconAction(R.drawable.ic_trash_2, stringResource(R.string.history_clear)) {
                        graph.core.clearLocalHistory()
                        cleared = true
                    }
                }
            }
        }
        val songs = if (cleared) emptyList() else page.value
        when {
            songs == null -> item { page.Show { } }
            songs.isEmpty() -> item { Notice(null, stringResource(R.string.history_empty), icon = R.drawable.ic_history) }
            else -> itemsIndexed(songs) { i, track -> SongRow(track) { graph.playback.playAll(songs, i) } }
        }
    }
}

@Composable
fun CollectionPage() {
    val graph = LocalGraph.current
    val records = remember(graph.account.version) { graph.core.collection() }
    TileGrid(records, end = { if (records.isEmpty()) span { Notice(null, stringResource(R.string.deck_collection_empty), icon = R.drawable.ic_disc_3) } }) {
        span { PageHead(stringResource(R.string.deck_collection), back = true) }
    }
}

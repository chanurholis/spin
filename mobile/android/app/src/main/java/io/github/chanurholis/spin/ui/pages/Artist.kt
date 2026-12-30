package io.github.chanurholis.spin.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import coil3.compose.AsyncImage
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.LocalFrame
import io.github.chanurholis.spin.ui.LocalNav
import io.github.chanurholis.spin.ui.Page
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.Pill
import io.github.chanurholis.spin.ui.ShelfTitle
import io.github.chanurholis.spin.ui.Show
import io.github.chanurholis.spin.ui.SongRow
import io.github.chanurholis.spin.ui.TileRow
import io.github.chanurholis.spin.ui.loaded
import io.github.chanurholis.spin.ui.short
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.launch
import uniffi.spin_core.ArtistProfile
import uniffi.spin_core.BandcampList
import uniffi.spin_core.CoreException
import uniffi.spin_core.NamedLink
import uniffi.spin_core.isBandcamp

@Composable
fun ArtistPage(id: String) {
    // Bandcamp's artists are their records, and no more.
    if (isBandcamp(id)) return BandcampTiles(BandcampList.Artist(id)) { span { PageHead(stringResource(R.string.source_bandcamp), back = true) } }
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val page = loaded("artist:$id") { graph.core.artist(id) }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
        val artist = page.value
        if (artist == null) {
            item { PageHead("", back = true) }
            item { page.Show { } }
            return@LazyColumn
        }
        item { Banner(artist) }
        if (artist.top.isNotEmpty()) {
            item { ShelfTitle(stringResource(R.string.artist_top), onAll = artist.topPlaylist?.let { { nav.open(Page.Playlist(it)) } }) }
            itemsIndexed(artist.top) { i, track -> SongRow(track, detail = track.album?.name ?: track.artistLine) { graph.playback.playAll(artist.top, i, id) } }
        }
        items(artist.releases) { shelf ->
            Column {
                ShelfTitle(shelf.title, onAll = shelf.more?.let { { nav.open(Page.Releases(NamedLink(artist.name, id), shelf.title, it)) } })
                TileRow(shelf.tiles)
            }
        }
        listOf(R.string.videos to artist.videos, R.string.playlists to artist.playlists, R.string.artist_similar to artist.similar).forEach { (title, tiles) ->
            if (tiles.isNotEmpty()) item {
                Column {
                    ShelfTitle(stringResource(title))
                    TileRow(tiles)
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Banner(artist: ArtistProfile) {
    val graph = LocalGraph.current
    val frame = LocalFrame.current
    val ground = palette.ground
    var subscribed by remember(artist) { mutableStateOf(artist.subscribed) }
    Column {
        Box(Modifier.fillMaxWidth().height(if (frame.short) 150.dp else if (frame.compact) 260.dp else 320.dp)) {
            artist.banner?.let { AsyncImage(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
            // The name stays readable over any picture.
            Box(Modifier.fillMaxSize().background(Brush.verticalGradient(0f to Color.Black.copy(alpha = 0.25f), 0.35f to Color.Transparent, 1f to ground)))
            PageHead("", back = true)
            Column(Modifier.align(Alignment.BottomStart).padding(horizontal = frame.gutter)) {
                Text(artist.name, color = palette.ink, style = Type.hero, maxLines = 2, overflow = TextOverflow.Ellipsis)
                val people = artist.monthlyAudience?.let { stringResource(R.string.artist_audience, short(it)) }
                    ?: artist.subscribers?.let { stringResource(R.string.artist_subscribers, short(it)) }
                if (people != null) Text(people, color = palette.dim, style = Type.small)
            }
        }
        FlowRow(Modifier.padding(horizontal = frame.gutter, vertical = 12.dp), Arrangement.spacedBy(8.dp), Arrangement.spacedBy(8.dp)) {
            if (artist.top.isNotEmpty()) {
                Pill(stringResource(R.string.play), icon = R.drawable.ic_play, main = true) { graph.playback.playAll(artist.top, 0, artist.id) }
                Pill(stringResource(R.string.radio), icon = R.drawable.ic_radio) { graph.playback.playMix(artist.top.first().id, artist.mix) }
            }
            artist.channelId?.let { channel ->
                Pill(stringResource(if (subscribed) R.string.subscribed else R.string.subscribe), icon = if (subscribed) R.drawable.ic_check else R.drawable.ic_plus) {
                    if (!graph.account.signedIn) return@Pill graph.say(R.string.sign_in_needed)
                    val on = !subscribed
                    subscribed = on
                    graph.scope.launch {
                        try {
                            graph.core.setSubscribed(channel, on)
                        } catch (e: CoreException) {
                            subscribed = !on
                            graph.say(e)
                        }
                    }
                }
            }
        }
        artist.description?.takeIf { it.isNotBlank() }?.let {
            var whole by rememberSaveable { mutableStateOf(false) }
            Text(it, Modifier.clickable { whole = !whole }.padding(horizontal = frame.gutter), palette.dim, style = Type.small, maxLines = if (whole) Int.MAX_VALUE else 3, overflow = TextOverflow.Ellipsis)
        }
    }
}

package io.github.chanurholis.spin.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.Cover
import io.github.chanurholis.spin.ui.Deck
import io.github.chanurholis.spin.ui.Glyph
import io.github.chanurholis.spin.ui.IconAction
import io.github.chanurholis.spin.ui.Line
import io.github.chanurholis.spin.ui.LocalFrame
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.ShelfTitle
import io.github.chanurholis.spin.ui.Show
import io.github.chanurholis.spin.ui.loaded
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.delay
import uniffi.spin_core.BandcampFormat
import uniffi.spin_core.BandcampList
import uniffi.spin_core.CoreException
import uniffi.spin_core.RackBin
import uniffi.spin_core.SearchKind
import uniffi.spin_core.Tile
import uniffi.spin_core.TileTarget

/** The turntable, and the rack its records come from: under it, or beside it where there's room. */
@Composable
fun TurntablePage() {
    val frame = LocalFrame.current
    if (frame.deckAside) {
        Column(Modifier.fillMaxSize()) {
            if (!frame.short) PageHead(stringResource(R.string.nav_turntable))
            Row(Modifier.weight(1f)) {
                BoxWithConstraints(Modifier.weight(if (frame.short) 1.3f else 1.4f).fillMaxHeight().padding(start = if (frame.short) 12.dp else frame.gutter, top = if (frame.short) 8.dp else 0.dp)) {
                    // What's under the deck keeps its room.
                    val wide = maxWidth
                    val high = if (frame.short) maxHeight - 4.dp else minOf(maxHeight - 76.dp, frame.height * 0.66f)
                    Column {
                        Deck(wide, high, upright = false)
                        if (!frame.short) OnDeck(Modifier.padding(top = 10.dp))
                    }
                }
                Rack(Modifier.weight(1f).fillMaxHeight())
            }
        }
    } else {
        Column(Modifier.fillMaxSize()) {
            PageHead(stringResource(R.string.nav_turntable))
            BoxWithConstraints(Modifier.fillMaxWidth().padding(horizontal = 12.dp), Alignment.Center) {
                Deck(maxWidth, frame.height * (if (frame.height < 700.dp) 0.5f else 0.54f), upright = true)
            }
            OnDeck(Modifier.padding(start = 16.dp, end = 12.dp, top = 8.dp))
            Rack(Modifier.weight(1f))
        }
    }
}

/** The record that's on, or what to do next. */
@Composable
private fun OnDeck(modifier: Modifier) {
    val graph = LocalGraph.current
    val table = graph.turntable
    val record = table.record
    // `inCollection` isn't watched by Compose: this is, and changes with it.
    var changes by remember { mutableIntStateOf(0) }
    Row(modifier.fillMaxWidth().height(58.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            if (record == null) {
                Text(stringResource(R.string.deck_pick), color = palette.dim, style = Type.body, maxLines = 2)
            } else {
                Line(record.title, Type.name)
                val hint = when {
                    !table.motor && !table.down -> R.string.deck_hint_start
                    !table.motor -> R.string.deck_hint_motor
                    !table.down -> R.string.deck_hint_arm
                    else -> null
                }
                val size = stringResource(if (record.sevenInch) R.string.deck_size_7 else R.string.deck_size_12)
                Line(hint?.let { stringResource(it) } ?: listOf(record.subtitle, size).filter { it.isNotBlank() }.joinToString(", "), Type.small, color = palette.dim)
            }
        }
        if (record != null) {
            val kept = remember(record, changes) { graph.core.inCollection(record.target) }
            IconAction(
                if (kept) R.drawable.ic_check else R.drawable.ic_plus,
                stringResource(if (kept) R.string.deck_remove else R.string.deck_add),
                fill = palette.raised,
            ) {
                graph.core.toggleCollection(record)
                changes++
            }
        }
    }
}

@Composable
private fun Rack(modifier: Modifier) {
    val graph = LocalGraph.current
    val focus = LocalFocusManager.current
    var query by rememberSaveable { mutableStateOf("") }
    val bandcamp = graph.settings.bandcamp
    val collection = remember(graph.turntable.record) { graph.core.collection() }
    val rack = if (bandcamp) {
        loaded("rack:bandcamp") { listOf(RackBin(graph.text(R.string.source_bandcamp), graph.core.bandcamp(BandcampList.Discover(BandcampFormat.VINYL), null).tiles)) }
    } else {
        loaded("rack") { graph.core.rack() }
    }
    var found by remember { mutableStateOf<List<Tile>?>(null) }
    LaunchedEffect(query, bandcamp) {
        if (query.isBlank()) {
            found = null
            return@LaunchedEffect
        }
        delay(350)
        found = try {
            if (bandcamp) graph.core.bandcamp(BandcampList.Search(query.trim()), null).tiles
            else graph.core.search(query.trim(), SearchKind.ALBUMS, null).tiles
        } catch (e: CoreException) {
            graph.say(e)
            null
        }
    }
    LazyColumn(modifier, contentPadding = PaddingValues(bottom = 14.dp)) {
        item {
            Row(
                Modifier.fillMaxWidth().padding(horizontal = LocalFrame.current.gutter, vertical = 6.dp).height(44.dp).clip(CircleShape).background(palette.raised).padding(start = 14.dp),
                Arrangement.spacedBy(10.dp),
                Alignment.CenterVertically,
            ) {
                Glyph(R.drawable.ic_search, tint = palette.dim, size = 18.dp)
                BasicTextField(
                    query,
                    { query = it },
                    Modifier.weight(1f),
                    textStyle = Type.body.copy(color = palette.ink),
                    singleLine = true,
                    cursorBrush = SolidColor(palette.redText),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                ) { field ->
                    Box(contentAlignment = Alignment.CenterStart) {
                        if (query.isEmpty()) Line(stringResource(R.string.deck_search), Type.body, color = palette.dim)
                        field()
                    }
                }
                if (query.isNotEmpty()) {
                    IconAction(R.drawable.ic_x, stringResource(R.string.close), iconSize = 18.dp, size = 44.dp) {
                        query = ""
                        focus.clearFocus()
                    }
                }
            }
        }
        val results = found
        if (results != null) {
            item { Bin(stringResource(R.string.albums), results) }
            return@LazyColumn
        }
        if (collection.isNotEmpty()) item { Bin(stringResource(R.string.deck_collection), collection) }
        val bins = rack.value
        if (bins == null) item { rack.Show { } } else items(bins) { Bin(it.title, it.records) }
    }
}

/** A row of sleeves: a tap puts the record on. */
@Composable
private fun Bin(title: String, records: List<Tile>) {
    val table = LocalGraph.current.turntable
    val focus = LocalFocusManager.current
    Column {
        ShelfTitle(title)
        LazyRow(contentPadding = PaddingValues(horizontal = LocalFrame.current.gutter), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            items(records.filter { it.target is TileTarget.Album }) { record ->
                val label = "${record.title}, ${record.subtitle}"
                Box(
                    Modifier
                        .size(LocalFrame.current.sleeve)
                        .clip(RoundedCornerShape(5.dp))
                        .clickable(onClickLabel = stringResource(R.string.deck_put_on), role = Role.Button) {
                            focus.clearFocus()
                            table.putOn(record)
                        }
                        .semantics { contentDescription = label },
                ) {
                    Cover(record.artwork, Modifier.fillMaxSize(), RoundedCornerShape(5.dp))
                    Text(
                        if (record.sevenInch) "7″" else "12″",
                        Modifier.align(Alignment.BottomEnd).padding(4.dp).background(Color.Black.copy(alpha = 0.65f), RoundedCornerShape(4.dp)).padding(horizontal = 5.dp),
                        Color.White,
                        style = Type.small,
                    )
                }
            }
        }
    }
}

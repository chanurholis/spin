package io.github.chanurholis.spin.ui

import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.SnapshotStateList
import uniffi.spin_core.NamedLink
import uniffi.spin_core.ReleaseSource
import uniffi.spin_core.TileTarget
import uniffi.spin_core.Track

enum class Tab { Home, Search, Turntable, Library }

sealed interface Page {
    /** Its place in saved scroll positions and loaded pages. */
    val key: String get() = toString()

    data class Root(val tab: Tab) : Page
    data class Album(val id: String) : Page
    data class Playlist(val id: String) : Page
    data class Artist(val id: String) : Page
    data class Releases(val artist: NamedLink, val title: String, val from: ReleaseSource) : Page
    data class Mood(val title: String, val params: String) : Page
    data class Related(val song: String) : Page
    data object Downloads : Page
    data object History : Page
    data object Collection : Page
    data object Together : Page
    data object Settings : Page
    data object SignIn : Page
}

/** What a sheet over the page shows. */
sealed interface Sheet {
    /** `row` and `playlist` are for a song in a playlist that's yours. */
    data class Song(val track: Track, val setId: String? = null, val playlist: String? = null) : Sheet
    data class AddTo(val songs: List<String>) : Sheet
    data object Sleep : Sheet
    data object Recognize : Sheet
}

enum class Panel { Art, Lyrics, Queue }

/** Which page shows: a stack of them for each tab. */
class Nav {
    var tab by mutableStateOf(Tab.Home)
        private set
    private val stacks = mutableStateMapOf<Tab, SnapshotStateList<Page>>()
    private val stack: SnapshotStateList<Page> get() = stacks.getOrPut(tab) { mutableStateListOf(Page.Root(tab)) }
    val page: Page get() = stacks[tab]?.lastOrNull() ?: Page.Root(tab)
    val deep: Boolean get() = (stacks[tab]?.size ?: 1) > 1
    val canGoBack: Boolean get() = deep || tab != Tab.Home

    var player by mutableStateOf<Panel?>(null)
    var sheet by mutableStateOf<Sheet?>(null)

    /** A tab; again, its first page. */
    fun go(to: Tab) {
        if (to == tab) stacks.remove(to)
        tab = to
        player = null
    }

    fun open(page: Page) {
        player = null
        sheet = null
        if (this.page != page) stack.add(page)
    }

    fun back() {
        if (deep) stack.removeAt(stack.lastIndex) else tab = Tab.Home
    }

    /** What a tile's click opens; a song plays, so that's the caller's. */
    fun open(target: TileTarget) {
        when (target) {
            is TileTarget.Album -> open(Page.Album(target.id))
            is TileTarget.Playlist -> open(Page.Playlist(target.id))
            is TileTarget.Artist -> open(Page.Artist(target.id))
            is TileTarget.Song -> {}
        }
    }
}

val LocalNav = compositionLocalOf<Nav> { error("no nav") }

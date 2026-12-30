package io.github.chanurholis.spin.ui

import androidx.activity.compose.BackHandler
import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.pages.ArtistPage
import io.github.chanurholis.spin.ui.pages.CollectionPage
import io.github.chanurholis.spin.ui.pages.DownloadsPage
import io.github.chanurholis.spin.ui.pages.HistoryPage
import io.github.chanurholis.spin.ui.pages.HomePage
import io.github.chanurholis.spin.ui.pages.LibraryPage
import io.github.chanurholis.spin.ui.pages.ListPageView
import io.github.chanurholis.spin.ui.pages.MoodPage
import io.github.chanurholis.spin.ui.pages.RelatedPage
import io.github.chanurholis.spin.ui.pages.ReleasesPage
import io.github.chanurholis.spin.ui.pages.SearchPageView
import io.github.chanurholis.spin.ui.pages.SettingsPage
import io.github.chanurholis.spin.ui.pages.SignInPage
import io.github.chanurholis.spin.ui.pages.TogetherPage
import io.github.chanurholis.spin.ui.pages.TurntablePage
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette

/** The app's frame: the page, the mini player, and the tabs under, beside or as a sidebar. */
@Composable
fun Shell() {
    val nav = LocalNav.current
    BoxWithConstraints(Modifier.fillMaxSize().background(palette.ground)) {
        val frame = frame()
        CompositionLocalProvider(LocalFrame provides frame) {
            BackHandler(nav.canGoBack) { nav.back() }
            if (frame.compact) {
                Column(Modifier.fillMaxSize()) {
                    Pages(Modifier.weight(1f).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)))
                    MiniPlayer(Modifier.padding(start = 8.dp, end = 8.dp, bottom = 6.dp))
                    TabBar()
                }
            } else {
                Row(Modifier.fillMaxSize()) {
                    Rail(frame)
                    Column(Modifier.weight(1f).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Vertical + WindowInsetsSides.End))) {
                        Pages(Modifier.weight(1f))
                        MiniPlayer(Modifier.padding(start = 12.dp, end = 12.dp, bottom = if (frame.short) 6.dp else 12.dp))
                    }
                }
            }
            AnimatedVisibility(nav.player != null, enter = slideInVertically { it }, exit = slideOutVertically { it }) {
                NowPlaying(nav.player ?: Panel.Art)
            }
            Sheets()
        }
    }
}

@Composable
private fun Pages(modifier: Modifier) {
    val nav = LocalNav.current
    val kept = rememberSaveableStateHolder()
    val page = nav.page
    Box(modifier.fillMaxWidth().imePadding()) {
        // Each page keeps where it was scrolled to while another is over it.
        kept.SaveableStateProvider(page.key) {
            when (page) {
                is Page.Root -> when (page.tab) {
                    Tab.Home -> HomePage()
                    Tab.Search -> SearchPageView()
                    Tab.Turntable -> TurntablePage()
                    Tab.Library -> LibraryPage()
                }
                is Page.Album -> ListPageView(page.id, true)
                is Page.Playlist -> ListPageView(page.id, false)
                is Page.Artist -> ArtistPage(page.id)
                is Page.Releases -> ReleasesPage(page)
                is Page.Mood -> MoodPage(page)
                is Page.Related -> RelatedPage(page.song)
                Page.Downloads -> DownloadsPage()
                Page.History -> HistoryPage()
                Page.Collection -> CollectionPage()
                Page.Together -> TogetherPage()
                Page.Settings -> SettingsPage()
                Page.SignIn -> SignInPage()
            }
        }
    }
}

private val Tab.icon: Int
    @DrawableRes get() = when (this) {
        Tab.Home -> R.drawable.ic_house
        Tab.Search -> R.drawable.ic_search
        Tab.Turntable -> R.drawable.ic_disc_3
        Tab.Library -> R.drawable.ic_library
    }

private val Tab.title: Int
    get() = when (this) {
        Tab.Home -> R.string.nav_home
        Tab.Search -> R.string.nav_search
        Tab.Turntable -> R.string.nav_turntable
        Tab.Library -> R.string.nav_library
    }

@Composable
private fun TabBar() {
    val nav = LocalNav.current
    val line = palette.line
    Row(
        Modifier
            .fillMaxWidth()
            .background(palette.surface)
            .drawBehind { drawLine(line, Offset.Zero, Offset(size.width, 0f), 1.dp.toPx()) }
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal))
            .padding(horizontal = 4.dp),
    ) {
        Tab.entries.forEach { tab ->
            TabButton(tab.icon, stringResource(tab.title), nav.tab == tab, Modifier.weight(1f)) { nav.go(tab) }
        }
    }
}

/** An icon over its name; the one that's open has its icon on red. */
@Composable
private fun TabButton(@DrawableRes icon: Int, title: String, on: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Column(
        modifier.heightIn(min = 60.dp).selectable(on, role = Role.Tab, onClick = onClick).padding(vertical = 6.dp),
        Arrangement.spacedBy(3.dp, Alignment.CenterVertically),
        Alignment.CenterHorizontally,
    ) {
        Box(Modifier.size(58.dp, 30.dp).clip(RoundedCornerShape(15.dp)).background(if (on) palette.red else Color.Transparent), Alignment.Center) {
            Glyph(icon, tint = if (on) palette.onRed else palette.dim)
        }
        Line(title, Type.small.copy(fontSize = Type.small.fontSize * 0.87f), color = if (on) palette.ink else palette.dim)
    }
}

@Composable
private fun Rail(frame: Frame) {
    val nav = LocalNav.current
    val line = palette.line
    Column(
        Modifier
            .fillMaxHeight()
            .background(palette.surface)
            .drawBehind { drawLine(line, Offset(size.width, 0f), Offset(size.width, size.height), 1.dp.toPx()) }
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Vertical + WindowInsetsSides.Start))
            .width(if (frame.sidebar) 228.dp else 84.dp)
            .padding(horizontal = if (frame.sidebar) 12.dp else 4.dp, vertical = if (frame.short) 4.dp else 20.dp),
        if (frame.short) Arrangement.SpaceEvenly else Arrangement.spacedBy(if (frame.sidebar) 2.dp else 8.dp),
    ) {
        if (!frame.sidebar) {
            Tab.entries.forEach { tab ->
                TabButton(tab.icon, stringResource(tab.title), nav.tab == tab, Modifier.fillMaxWidth()) { nav.go(tab) }
            }
            return@Column
        }
        Row(Modifier.padding(start = 10.dp, bottom = 18.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
            Glyph(R.drawable.ic_mark, tint = palette.red, size = 28.dp)
            Text("Spin", color = palette.ink, style = Type.shelf)
        }
        val page = nav.page
        Tab.entries.forEach { tab ->
            SideRow(tab.icon, stringResource(tab.title), nav.tab == tab && page != Page.Together && page != Page.Settings) { nav.go(tab) }
        }
        SideRow(R.drawable.ic_users, stringResource(R.string.nav_together), page == Page.Together) { nav.open(Page.Together) }
        SideRow(R.drawable.ic_settings, stringResource(R.string.nav_settings), page == Page.Settings) { nav.open(Page.Settings) }
    }
}

@Composable
private fun SideRow(@DrawableRes icon: Int, title: String, on: Boolean, onClick: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .height(48.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(if (on) palette.raised else Color.Transparent)
            .selectable(on, role = Role.Tab, onClick = onClick)
            .padding(horizontal = 12.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Glyph(icon, tint = if (on) palette.redText else palette.dim)
        Line(title, Type.body, color = if (on) palette.ink else palette.dim)
    }
}

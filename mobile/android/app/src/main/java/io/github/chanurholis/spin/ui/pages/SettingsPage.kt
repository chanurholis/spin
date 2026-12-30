package io.github.chanurholis.spin.ui.pages

import android.content.Intent
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import coil3.compose.AsyncImage
import io.github.chanurholis.spin.BuildConfig
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.data.Look
import io.github.chanurholis.spin.ui.AskText
import io.github.chanurholis.spin.ui.Glyph
import io.github.chanurholis.spin.ui.LocalNav
import io.github.chanurholis.spin.ui.Page
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.SettingCard
import io.github.chanurholis.spin.ui.SettingRow
import io.github.chanurholis.spin.ui.ShelfTitle
import io.github.chanurholis.spin.ui.SwitchRow
import io.github.chanurholis.spin.ui.TextAction
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.launch
import uniffi.spin_core.CodeName
import uniffi.spin_core.CoreException
import uniffi.spin_core.contentCountries
import uniffi.spin_core.contentLanguages

private enum class Asking { Theme, Language, Country, ListenBrainz }

private const val SOURCE_CODE = "https://github.com/chanurholis/spin"

@Composable
fun SettingsPage() {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    val context = LocalContext.current
    val settings = graph.settings
    val account = graph.account
    var asking by remember { mutableStateOf<Asking?>(null) }
    var bandcampFirst by remember { mutableStateOf(graph.core.bandcampFirst()) }
    var listenbrainz by remember { mutableStateOf(graph.core.listenbrainzUser()) }
    val languages = remember { contentLanguages() }
    val countries = remember { contentCountries() }
    val themes = listOf(Look.System to R.string.settings_theme_system, Look.Dark to R.string.settings_theme_dark, Look.Light to R.string.settings_theme_light)

    /** What pages were loaded in another language, or with explicit songs, isn't right any more. */
    fun content(change: () -> Unit) {
        change()
        settings.applyTo(graph.core)
        account.changed()
    }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp)) {
        item { PageHead(stringResource(R.string.nav_settings), back = true) }
        item {
            SettingCard {
                if (account.signedIn) {
                    val info = account.info
                    SettingRow(
                        info?.name ?: stringResource(R.string.settings_account),
                        detail = if (info?.premium == true) stringResource(R.string.settings_premium) else null,
                        icon = if (info?.photo == null) R.drawable.ic_circle_user else null,
                    ) { info?.photo?.let { AsyncImage(it, null, Modifier.size(36.dp).clip(CircleShape)) } }
                    SettingRow(stringResource(R.string.sign_out), icon = R.drawable.ic_log_out, onClick = account::signOut)
                } else {
                    SettingRow(stringResource(R.string.sign_in_title), detail = stringResource(R.string.library_sign_in), icon = R.drawable.ic_circle_user, onClick = { nav.open(Page.SignIn) })
                }
                SettingRow(stringResource(R.string.nav_together), icon = R.drawable.ic_users, onClick = { nav.open(Page.Together) })
            }
        }
        item { ShelfTitle(stringResource(R.string.settings_playback)) }
        item {
            SettingCard {
                SwitchRow(stringResource(R.string.settings_quality), settings.highQuality, detail = stringResource(R.string.settings_quality_hint)) {
                    settings.highQuality = it
                    graph.core.setHighQuality(it)
                }
                SwitchRow(stringResource(R.string.settings_loudness), settings.loudness, detail = stringResource(R.string.settings_loudness_hint)) {
                    settings.loudness = it
                    graph.playback.loudnessChanged()
                }
                SwitchRow(stringResource(R.string.settings_autoplay), settings.autoplay, detail = stringResource(R.string.settings_autoplay_hint)) { settings.autoplay = it }
                SwitchRow(stringResource(R.string.settings_bandcamp_first), bandcampFirst, detail = stringResource(R.string.settings_bandcamp_first_hint)) {
                    if (settings.setBandcampFirst(graph.core, it)) bandcampFirst = it
                }
                SwitchRow(stringResource(R.string.settings_wifi_downloads), settings.wifiDownloads) { settings.wifiDownloads = it }
            }
        }
        item { ShelfTitle(stringResource(R.string.settings_content)) }
        item {
            SettingCard {
                SettingRow(stringResource(R.string.settings_content_language), detail = languages.named(settings.contentLanguage), onClick = { asking = Asking.Language })
                SettingRow(stringResource(R.string.settings_content_country), detail = countries.named(settings.contentCountry), onClick = { asking = Asking.Country })
                SwitchRow(stringResource(R.string.settings_videos), settings.videos) { settings.videos = it }
                SwitchRow(stringResource(R.string.settings_restricted), settings.restricted, detail = stringResource(R.string.settings_restricted_hint)) { content { settings.restricted = it } }
            }
        }
        item { ShelfTitle(stringResource(R.string.settings_appearance)) }
        item {
            SettingCard {
                SettingRow(stringResource(R.string.settings_theme), detail = stringResource(themes.first { it.first == settings.look }.second), onClick = { asking = Asking.Theme })
            }
        }
        item { ShelfTitle(stringResource(R.string.settings_connections)) }
        item {
            SettingCard {
                SettingRow(stringResource(R.string.settings_listenbrainz), detail = listenbrainz) {
                    TextAction(stringResource(if (listenbrainz == null) R.string.settings_connect else R.string.settings_disconnect)) {
                        if (listenbrainz == null) {
                            asking = Asking.ListenBrainz
                        } else {
                            graph.core.disconnectListenbrainz()
                            listenbrainz = null
                        }
                    }
                }
            }
        }
        item { ShelfTitle(stringResource(R.string.settings_about)) }
        item {
            SettingCard {
                SettingRow("Spin", detail = stringResource(R.string.settings_version, BuildConfig.VERSION_NAME))
                SettingRow(stringResource(R.string.settings_source_code), detail = stringResource(R.string.settings_license), onClick = { context.startActivity(Intent(Intent.ACTION_VIEW, SOURCE_CODE.toUri())) })
            }
        }
    }
    val close = { asking = null }
    when (asking) {
        Asking.Theme -> Choose(stringResource(R.string.settings_theme), themes.map { (look, name) -> look.name to stringResource(name) }, settings.look.name, close) { settings.look = Look.valueOf(it) }
        Asking.Language -> Choose(stringResource(R.string.settings_content_language), languages.map { it.code to it.name }, languages.code(settings.contentLanguage), close) { content { settings.contentLanguage = it } }
        Asking.Country -> Choose(stringResource(R.string.settings_content_country), countries.map { it.code to it.name }, countries.code(settings.contentCountry), close) { content { settings.contentCountry = it } }
        Asking.ListenBrainz -> AskText(stringResource(R.string.settings_listenbrainz), stringResource(R.string.settings_listenbrainz_token), stringResource(R.string.settings_connect), close) { token ->
            close()
            graph.scope.launch {
                try {
                    listenbrainz = graph.core.connectListenbrainz("", token)
                } catch (e: CoreException) {
                    graph.say(e)
                }
            }
        }
        null -> {}
    }
}

/** The one of the list a phone's own `in-ID` or `pt-BR` stands for. */
private fun List<CodeName>.code(tag: String): String? =
    (find { it.code.equals(tag, true) } ?: find { it.code.equals(tag.substringBefore('-'), true) })?.code

private fun List<CodeName>.named(tag: String): String = code(tag)?.let { code -> first { it.code == code }.name } ?: tag

@Composable
private fun Choose(title: String, options: List<Pair<String, String>>, chosen: String?, close: () -> Unit, choose: (String) -> Unit) {
    AlertDialog(
        onDismissRequest = close,
        confirmButton = { TextAction(stringResource(R.string.done), onClick = close) },
        title = { Text(title, style = Type.shelf) },
        text = {
            LazyColumn(Modifier.fillMaxWidth()) {
                items(options, key = { it.first }) { (code, name) ->
                    SettingRow(name, onClick = {
                        choose(code)
                        close()
                    }) { if (code == chosen) Glyph(R.drawable.ic_check, tint = palette.redText, size = 20.dp) }
                }
            }
        },
        containerColor = palette.surface,
    )
}

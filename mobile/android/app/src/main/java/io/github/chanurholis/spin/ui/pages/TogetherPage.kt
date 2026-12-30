package io.github.chanurholis.spin.ui.pages

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.LocalFrame
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.Pill
import io.github.chanurholis.spin.ui.SettingCard
import io.github.chanurholis.spin.ui.SettingRow
import io.github.chanurholis.spin.ui.SwitchRow
import io.github.chanurholis.spin.ui.share
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import uniffi.spin_core.roomCode

@Composable
fun TogetherPage() {
    val together = LocalGraph.current.together
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        item { PageHead(stringResource(R.string.nav_together), back = true) }
        if (!together.active) {
            item { Start() }
            return@LazyColumn
        }
        item { Invite() }
        if (together.hosting) item {
            SettingCard(Modifier.padding(top = 20.dp)) {
                SwitchRow(stringResource(R.string.together_add), together.add) { together.allow(add = it) }
                SwitchRow(stringResource(R.string.together_control), together.control) { together.allow(control = it) }
            }
        }
        items(together.members, key = { it.id }) { member ->
            val what = listOfNotNull(
                stringResource(R.string.together_host).takeIf { member.id == together.host },
                stringResource(R.string.together_you).takeIf { member.id == together.you },
            ).joinToString(", ")
            SettingRow(member.name, Modifier.padding(horizontal = LocalFrame.current.gutter - 14.dp), what.ifEmpty { null }, R.drawable.ic_circle_user)
        }
        item {
            Pill(stringResource(if (together.hosting) R.string.together_end else R.string.together_leave), Modifier.padding(top = 20.dp)) { together.leave() }
        }
    }
}

@Composable
private fun Start() {
    val graph = LocalGraph.current
    var typed by rememberSaveable { mutableStateOf("") }
    val code = roomCode(typed)
    Column(Modifier.fillMaxWidth().padding(horizontal = LocalFrame.current.gutter), Arrangement.spacedBy(16.dp)) {
        Text(stringResource(R.string.together_intro), color = palette.dim, style = Type.body)
        OutlinedTextField(
            graph.settings.roomName,
            { graph.settings.roomName = it.take(40) },
            Modifier.fillMaxWidth(),
            label = { Text(stringResource(R.string.together_name)) },
            placeholder = { Text(graph.together.name) },
            singleLine = true,
        )
        Pill(stringResource(R.string.together_start), Modifier.fillMaxWidth(), R.drawable.ic_users, main = true) { graph.together.create() }
        Row(Modifier.padding(top = 12.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
            OutlinedTextField(
                typed,
                { typed = it },
                Modifier.weight(1f),
                label = { Text(stringResource(R.string.together_code)) },
                singleLine = true,
                keyboardOptions = KeyboardOptions(KeyboardCapitalization.Characters, autoCorrectEnabled = false),
            )
            Pill(stringResource(R.string.together_join), enabled = typed.isNotBlank()) {
                if (code != null) graph.together.join(code) else graph.say(R.string.together_bad_code)
            }
        }
    }
}

@Composable
private fun Invite() {
    val graph = LocalGraph.current
    val together = graph.together
    val context = LocalContext.current
    Column(Modifier.fillMaxWidth().padding(horizontal = LocalFrame.current.gutter), Arrangement.spacedBy(14.dp), Alignment.CenterHorizontally) {
        Text(together.code, color = palette.ink, style = Type.hero.copy(fontSize = 40.sp, lineHeight = 48.sp, fontWeight = FontWeight.Bold, letterSpacing = 3.sp), textAlign = TextAlign.Center)
        if (!together.joined) Text(stringResource(R.string.together_connecting), color = palette.dim, style = Type.body)
        val text = stringResource(R.string.together_share_text, together.link)
        val label = stringResource(R.string.together_code)
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Pill(stringResource(R.string.together_copy), icon = R.drawable.ic_copy) {
                (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText(label, together.code))
            }
            Pill(stringResource(R.string.together_invite), icon = R.drawable.ic_share_2, main = true) { share(context, text) }
        }
    }
}

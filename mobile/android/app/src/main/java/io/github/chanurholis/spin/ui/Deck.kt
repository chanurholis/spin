package io.github.chanurholis.spin.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import uniffi.spin_core.DeckLayout
import uniffi.spin_core.armAngle
import uniffi.spin_core.armReach
import uniffi.spin_core.armRest
import uniffi.spin_core.deckLayout
import uniffi.spin_core.faderAlong
import uniffi.spin_core.faderPitch
import uniffi.spin_core.platterSpeed
import uniffi.spin_core.recordGaps
import uniffi.spin_core.recordSize
import uniffi.spin_core.stylusPlace
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.hypot
import kotlin.math.sin

/** How near the stylus a finger takes the arm. */
private const val GRAB = 34f

/** What a finger on the deck has hold of. */
private enum class Held { Nothing, Arm, Pitch }

/**
 * The turntable, drawn to the sums the desktop's has (`deck_layout` in the core): the
 * platter turns while the motor is on, the arm goes where a finger takes it, and the song
 * under the stylus plays.
 */
@Composable
fun Deck(roomWidth: Dp, roomHeight: Dp, upright: Boolean, modifier: Modifier = Modifier) {
    val table = LocalGraph.current.turntable
    val layout = remember(roomWidth, roomHeight, upright) { deckLayout(roomWidth.value, roomHeight.value, upright) }
    val seven = table.sevenInch
    val size = remember(seven) { recordSize(seven) }
    val gaps = remember(table.songs) { recordGaps(table.durations) }
    val haveRecord = table.record != null

    var turn by remember { mutableFloatStateOf(0f) }
    var arm by remember { mutableFloatStateOf(armRest()) }
    var held by remember { mutableStateOf<Float?>(null) }
    // Turns a second.
    var speed by remember { mutableFloatStateOf(0f) }

    LaunchedEffect(layout, seven, table.motor, table.down, table.fast, table.pitch, held != null) {
        // It comes up to speed, and runs down, as a heavy platter does.
        val goal = if (table.motor) platterSpeed(table.fast, table.pitch) else 0f
        var last = 0L
        while (true) {
            var still = false
            withFrameNanos { now ->
                val dt = if (last == 0L) 0f else ((now - last) / 1e9f).coerceAtMost(0.1f)
                last = now
                speed += (goal - speed) * (1 - exp(-dt / 0.23f))
                turn = (turn + speed * 360f * dt) % 360f
                val want = held ?: if (table.down) armAngle(layout, seven, table.place) else armRest()
                arm = held ?: (arm + (want - arm) * (1 - exp(-dt / 0.12f)))
                still = held == null && !table.motor && abs(speed) < 0.002f && abs(want - arm) < 0.001f
            }
            // Nothing moves: no more frames until something does.
            if (still) break
        }
    }

    val latest by rememberUpdatedState(layout)
    Box(modifier.size(layout.width.dp, layout.height.dp)) {
        Canvas(Modifier.fillMaxSize()) { plinth(layout, table.motor, haveRecord, size.edge, size.runOut, gaps) }
        table.record?.let { record ->
            val across = (layout.platterRadius * size.label * 2).dp
            Cover(
                record.artwork,
                Modifier.absoluteOffset(layout.platterX.dp - across / 2, layout.platterY.dp - across / 2).size(across).graphicsLayer { rotationZ = turn },
                CircleShape,
            )
        }
        val tonearm = stringResource(R.string.deck_tonearm)
        Canvas(
            Modifier
                .fillMaxSize()
                .semantics {
                    contentDescription = tonearm
                    progressBarRangeInfo = ProgressBarRangeInfo(if (table.down) table.place else 0f, 0f..1f)
                    setProgress { to ->
                        table.lower(to)
                        true
                    }
                }
                .pointerInput(Unit) {
                    awaitEachGesture {
                        val down = awaitFirstDown()
                        val l = latest
                        fun at(o: Offset) = Offset(o.x / density, o.y / density)
                        val from = at(down.position)
                        val tip = Offset(l.pivotX + cos(arm) * l.armLength, l.pivotY + sin(arm) * l.armLength)
                        fun angle(o: Offset) = atan2(o.y - l.pivotY, o.x - l.pivotX)
                        val grip = arm - angle(from)
                        val what = when {
                            hypot(from.x - tip.x, from.y - tip.y) < GRAB -> Held.Arm
                            onFader(l, from) -> Held.Pitch
                            else -> Held.Nothing
                        }
                        // Anything else is the page's, to scroll by.
                        if (what == Held.Nothing) return@awaitEachGesture
                        down.consume()
                        fun move(o: Offset) {
                            if (what == Held.Arm) held = armReach(l, table.sevenInch, angle(o) + grip)
                            else table.pitchTo(faderPitch(alongFader(l, o)))
                        }
                        move(from)
                        while (true) {
                            val change = awaitPointerEvent().changes.find { it.id == down.id } ?: break
                            if (!change.pressed) break
                            change.consume()
                            move(at(change.position))
                        }
                        held?.let { a ->
                            val place = stylusPlace(l, table.sevenInch, a)
                            if (place != null && table.record != null) table.lower(place) else table.lift()
                        }
                        held = null
                    }
                },
        ) { arm(layout, arm, held != null || !table.down) }
        Keys(layout)
        Pitch(layout)
    }
}

private fun onFader(l: DeckLayout, o: Offset) =
    if (l.upright) abs(o.y - l.faderY0) < 24 && o.x > l.faderX0 - 14 && o.x < l.faderX1 + 14
    else abs(o.x - l.faderX0) < 26 && o.y > l.faderY0 - 14 && o.y < l.faderY1 + 14

private fun alongFader(l: DeckLayout, o: Offset) =
    (if (l.upright) (o.x - l.faderX0) / (l.faderX1 - l.faderX0) else (o.y - l.faderY0) / (l.faderY1 - l.faderY0)).coerceIn(0f, 1f)

private fun DrawScope.plinth(l: DeckLayout, motor: Boolean, record: Boolean, edge: Float, runOut: Float, gaps: List<Float>) {
    val r = l.platterRadius.dp.toPx()
    val c = Offset(l.platterX.dp.toPx(), l.platterY.dp.toPx())
    val hair = 1.dp.toPx()
    drawRoundRect(Brush.verticalGradient(listOf(Color(0xFF2C2C33), Color(0xFF17171B))), cornerRadius = CornerRadius(18.dp.toPx()))
    drawCircle(Color.Black.copy(alpha = 0.5f), r + hair, c)
    drawCircle(Color(0xFF8C8C8C), r, c)
    // The strobe's dots round the platter, lit every other one while the motor is on.
    repeat(96) { i ->
        val a = i / 96f * 2 * PI.toFloat()
        val lit = motor && i % 2 == 0
        drawCircle(if (lit) Color(0xFFFF5A4A) else Color(0xFF5C5C5C), 1.1f * hair, Offset(c.x + cos(a) * r * 0.975f, c.y + sin(a) * r * 0.975f))
    }
    drawCircle(Color(0xFF1A1A1E), r * 0.95f, c)
    if (!record) {
        // The mat's rings, and the spindle.
        for (i in 1..5) drawCircle(Color.White.copy(alpha = 0.04f), r * 0.95f * i / 6, c, style = Stroke(hair))
        drawCircle(Color(0xFFCFCFCF), 3.4f * hair, c)
        return
    }
    val black = Color(0xFF0B0B0D)
    drawCircle(black, r * edge, c)
    val outer = r * edge - 3 * hair
    val inner = r * runOut
    var groove = inner
    var k = 0
    while (groove < outer) {
        drawCircle(Color.White.copy(alpha = 0.02f + (k * 7 % 5) * 0.008f), groove, c, style = Stroke(0.55f * hair))
        groove += 1.7f * hair
        k++
    }
    gaps.forEach { drawCircle(black, outer - (outer - inner) * it, c, style = Stroke(2.2f * hair)) }
    // The light's two streaks across the grooves; they stand still while the record turns.
    val white = Color.White
    val sheen = Brush.sweepGradient(
        0f to white.copy(alpha = 0f), 0.06f to white.copy(alpha = 0f), 0.13f to white.copy(alpha = 0.13f), 0.20f to white.copy(alpha = 0f),
        0.56f to white.copy(alpha = 0f), 0.63f to white.copy(alpha = 0.13f), 0.70f to white.copy(alpha = 0f), 1f to white.copy(alpha = 0f),
        center = c,
    )
    drawCircle(sheen, outer, c)
}

private fun DrawScope.arm(l: DeckLayout, angle: Float, lifted: Boolean) {
    val hair = 1.dp.toPx()
    val r = l.platterRadius * hair
    val pivot = Offset(l.pivotX * hair, l.pivotY * hair)
    val along = Offset(cos(angle), sin(angle))
    val tip = pivot + along * (l.armLength * hair)
    // The headshell is turned inward, as an S-shaped arm's.
    val shell = Offset(cos(angle - 0.38f), sin(angle - 0.38f))
    val neck = tip - shell * (r * 0.13f)
    val back = pivot - along * (r * 0.2f)
    // The shadow falls further from a lifted arm.
    val fall = (if (lifted) 8f else 2.5f) * hair
    val shadow = Offset(fall, 1.4f * fall)
    drawCircle(Color(0xFFCFCFCF), 3.4f * hair, Offset(l.platterX * hair, l.platterY * hair))
    drawCircle(Color(0xFF222225), r * 0.15f, pivot)
    drawLine(Color.Black.copy(alpha = 0.35f), back + shadow, neck + shadow, 6 * hair)
    drawLine(Color(0xFF3F3F45), pivot - along * (r * 0.1f), pivot - along * (r * 0.3f), r * 0.11f)
    drawLine(Color(0xFFB8B8BB), back, neck, 4.6f * hair)
    drawLine(Color(0xFF2D2D31), neck, tip, r * 0.07f)
    drawLine(Color(0xFFD7263D), tip - shell * (r * 0.045f), tip, r * 0.075f)
    drawCircle(Color(0xFF707074), r * 0.07f, pivot)
    drawCircle(Color(0xFFBCBCBE), r * 0.045f, pivot)
}

@Composable
private fun Keys(l: DeckLayout) {
    val table = LocalGraph.current.turntable
    val left = l.height * 0.05f
    val (motor, slow, quick, cue) = if (l.upright) listOf(16f to 112f, 136f to 46f, 188f to 46f, l.width - 74f to 58f)
    else listOf(left to 104f, left + 112 to 44f, left + 162 to 44f, left + 212 to 54f)
    Key(l, motor, stringResource(R.string.deck_start_stop), table.motor, table::startStop)
    Key(l, slow, "33", !table.fast) { table.turnAt(false) }
    Key(l, quick, "45", table.fast) { table.turnAt(true) }
    Key(l, cue, stringResource(if (table.down) R.string.deck_lift else R.string.deck_lower), !table.down, table::liftOrLower)
}

@Composable
private fun Key(l: DeckLayout, place: Pair<Float, Float>, text: String, on: Boolean, press: () -> Unit) {
    val shape = RoundedCornerShape(7.dp)
    Row(
        Modifier
            .absoluteOffset(place.first.dp, (l.keysY - 22).dp)
            .size(place.second.dp, 44.dp)
            .clip(shape)
            .background(Color(0xFF0E0E11))
            .toggleable(on, role = Role.Button) { press() }
            .drawBehind { drawRoundRect(Color(0xFF38383E), size = Size(size.width, size.height - 2.dp.toPx()), cornerRadius = CornerRadius(7.dp.toPx())) },
        Arrangement.spacedBy(5.dp, Alignment.CenterHorizontally),
        Alignment.CenterVertically,
    ) {
        Box(Modifier.size(5.dp).background(if (on) Color(0xFFFF5A4A) else Color(0xFF5A5A60), CircleShape))
        Text(text, color = Color(0xFFE9E8EA), style = KeyText, maxLines = 1, softWrap = false)
    }
}

private val KeyText = TextStyle(fontSize = 11.sp, fontWeight = FontWeight.SemiBold)

@Composable
private fun Pitch(l: DeckLayout) {
    val table = LocalGraph.current.turntable
    val along = faderAlong(table.pitch)
    val shown = "%s%.1f%%".format(if (table.pitch < 0) "−" else "+", abs(table.pitch) * 100)
    val label = stringResource(R.string.deck_pitch)
    // Drawn here, dragged on the canvas under it: only a screen reader sets it here.
    Canvas(
        Modifier.absoluteOffset((l.faderX0 - 12).dp, (l.faderY0 - 13).dp).size((l.faderX1 - l.faderX0 + 24).dp, (l.faderY1 - l.faderY0 + 26).dp).semantics {
            contentDescription = label
            stateDescription = shown
            progressBarRangeInfo = ProgressBarRangeInfo(along, 0f..1f)
            setProgress { to ->
                table.pitchTo(faderPitch(to))
                true
            }
        },
    ) {
        val hair = 1.dp.toPx()
        val round = CornerRadius(2.5f * hair)
        if (l.upright) {
            val (x0, y, long) = Triple(12 * hair, 13 * hair, size.width - 24 * hair)
            drawRoundRect(Color(0xFF0B0B0D), Offset(x0, y - 2.5f * hair), Size(long, 5 * hair), round)
            val x = x0 + long * along
            drawRoundRect(Color(0xFFD2D2D5), Offset(x - 7 * hair, 0f), Size(14 * hair, 26 * hair), CornerRadius(4 * hair))
            drawRect(Color(0xFFD7263D), Offset(x - 0.75f * hair, 0f), Size(1.5f * hair, 26 * hair))
        } else {
            val (x, y0, long) = Triple(12 * hair, 13 * hair, size.height - 26 * hair)
            drawRoundRect(Color(0xFF0B0B0D), Offset(x - 2.5f * hair, y0), Size(5 * hair, long), round)
            val y = y0 + long * along
            drawRoundRect(Color(0xFFD2D2D5), Offset(0f, y - 7 * hair), Size(24 * hair, 14 * hair), CornerRadius(4 * hair))
            drawRect(Color(0xFFD7263D), Offset(0f, y - 0.75f * hair), Size(24 * hair, 1.5f * hair))
        }
    }
    val (x, y) = if (l.upright) 16f to l.faderY0 - 9 else l.faderX0 - 26 to l.faderY0 - 32
    Box(Modifier.absoluteOffset(x.dp, y.dp).size(52.dp, 18.dp), Alignment.Center) {
        Text(shown, color = Color(0xFFC9C8CC), style = KeyText.copy(fontWeight = FontWeight.Medium), maxLines = 1, softWrap = false)
    }
}

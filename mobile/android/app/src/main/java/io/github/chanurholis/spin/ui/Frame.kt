package io.github.chanurholis.spin.ui

import androidx.compose.foundation.layout.BoxWithConstraintsScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** How the app is laid out for the room it has: docs/mobile/PRD.md has the rules. */
@Immutable
data class Frame(val width: Dp, val height: Dp) {
    /** A phone on its side: nothing stands above anything it needn't. */
    val short: Boolean get() = height <= 480.dp
    val compact: Boolean get() = width < 600.dp
    val sidebar: Boolean get() = width >= 840.dp && !short
    val rail: Boolean get() = !compact && !sidebar
    /** Lyrics or the queue beside the cover. */
    val twoColumns: Boolean get() = !compact && width >= height
    /** The rack beside the deck. */
    val deckAside: Boolean get() = sidebar || short
    val gutter: Dp get() = if (sidebar) 28.dp else if (compact) 16.dp else 24.dp
    val card: Dp get() = if (compact) 148.dp else 168.dp
    /** A record in the turntable's rack. */
    val sleeve: Dp get() = if (sidebar) 116.dp else 92.dp
}

/**
 * From the pixels and the density read here, not `maxWidth`: when only the density changes
 * (the system's display size setting), the scope keeps the old one.
 */
@Composable
fun BoxWithConstraintsScope.frame() = with(LocalDensity.current) { Frame(constraints.maxWidth.toDp(), constraints.maxHeight.toDp()) }

val LocalFrame = staticCompositionLocalOf { Frame(393.dp, 852.dp) }

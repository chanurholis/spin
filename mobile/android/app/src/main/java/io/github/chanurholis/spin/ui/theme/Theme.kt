package io.github.chanurholis.spin.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.chanurholis.spin.data.Look

/** The design's colors. The same names are in docs/mobile/mockup/mockup.css and iOS's Theme.swift. */
@Immutable
data class Palette(
    val dark: Boolean,
    val ground: Color,
    val surface: Color,
    val raised: Color,
    val ink: Color,
    val dim: Color,
    val line: Color,
    /** Red as text, which the brand's own red is too dark or too weak for. */
    val redText: Color,
) {
    val red = Color(0xFFD7263D)
    val onRed = Color.White
    val bandcamp = Color(0xFF1DA0C3)
}

val DarkPalette = Palette(
    dark = true,
    ground = Color(0xFF0B0B0D),
    surface = Color(0xFF17171B),
    raised = Color(0xFF232329),
    ink = Color(0xFFF2F0EE),
    dim = Color(0xFFA5A2AB),
    line = Color.White.copy(alpha = 0.09f),
    redText = Color(0xFFFF6474),
)

val LightPalette = Palette(
    dark = false,
    ground = Color(0xFFF3F3F5),
    surface = Color.White,
    raised = Color(0xFFE6E6EA),
    ink = Color(0xFF17171B),
    dim = Color(0xFF5E5B66),
    line = Color.Black.copy(alpha = 0.10f),
    redText = Color(0xFFB91C31),
)

/** Now playing's, over the cover's color. */
val PlayerPalette = DarkPalette.copy(
    surface = Color.White.copy(alpha = 0.10f),
    raised = Color.White.copy(alpha = 0.13f),
    ink = Color.White,
    dim = Color.White.copy(alpha = 0.68f),
    line = Color.White.copy(alpha = 0.20f),
    redText = Color(0xFFFF8793),
)

val LocalPalette = staticCompositionLocalOf { DarkPalette }

/** `palette.ink` and the like, wherever something is drawn. */
val palette: Palette
    @Composable get() = LocalPalette.current

val CoverShape = RoundedCornerShape(8.dp)
val CardShape = RoundedCornerShape(14.dp)
val SheetShape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp)

object Type {
    val page = TextStyle(fontSize = 26.sp, lineHeight = 32.sp, fontWeight = FontWeight.Medium)
    val hero = TextStyle(fontSize = 25.sp, lineHeight = 30.sp, fontWeight = FontWeight.Bold)
    val shelf = TextStyle(fontSize = 20.sp, lineHeight = 26.sp, fontWeight = FontWeight.Bold)
    val name = TextStyle(fontSize = 15.sp, lineHeight = 21.sp, fontWeight = FontWeight.SemiBold)
    val body = TextStyle(fontSize = 15.sp, lineHeight = 21.sp)
    val small = TextStyle(fontSize = 13.sp, lineHeight = 18.sp)
}

@Composable
fun WithPalette(palette: Palette, content: @Composable () -> Unit) {
    val base = if (palette.dark) darkColorScheme() else lightColorScheme()
    MaterialTheme(
        colorScheme = base.copy(
            primary = palette.red,
            onPrimary = palette.onRed,
            secondary = palette.red,
            background = palette.ground,
            onBackground = palette.ink,
            surface = palette.ground,
            onSurface = palette.ink,
            surfaceVariant = palette.raised,
            onSurfaceVariant = palette.dim,
            surfaceContainerLow = palette.surface,
            surfaceContainer = palette.surface,
            surfaceContainerHigh = palette.surface,
            surfaceContainerHighest = palette.raised,
            outline = palette.dim,
            outlineVariant = palette.line,
        ),
        typography = Typography(bodyLarge = Type.body, bodyMedium = Type.body),
    ) {
        CompositionLocalProvider(LocalPalette provides palette, content = content)
    }
}

@Composable
fun isDark(look: Look): Boolean = when (look) {
    Look.System -> isSystemInDarkTheme()
    Look.Dark -> true
    Look.Light -> false
}

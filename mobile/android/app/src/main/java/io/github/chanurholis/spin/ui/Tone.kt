package io.github.chanurholis.spin.ui

import android.content.Context
import android.graphics.Bitmap
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import coil3.SingletonImageLoader
import coil3.request.ImageRequest
import coil3.request.SuccessResult
import coil3.request.allowHardware
import coil3.toBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private val NoTone = Color(0xFF26262C)

/** A dark color from a cover, for the player behind it: white text stays readable on it. */
@Composable
fun coverTone(url: String?): Color {
    val context = LocalContext.current
    var tone by remember { mutableStateOf(NoTone) }
    LaunchedEffect(url) { tone = url?.let { read(context, it) } ?: NoTone }
    return tone
}

private suspend fun read(context: Context, url: String): Color? {
    val request = ImageRequest.Builder(context).data(url).size(48).allowHardware(false).build()
    val image = (SingletonImageLoader.get(context).execute(request) as? SuccessResult)?.image ?: return null
    return withContext(Dispatchers.Default) { tone(image.toBitmap(48, 48, Bitmap.Config.ARGB_8888)) }
}

/** The mean color, the vivid pixels counting most, brought to one darkness. */
private fun tone(bitmap: Bitmap): Color {
    val pixels = IntArray(bitmap.width * bitmap.height)
    bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
    val sum = FloatArray(4)
    for (p in pixels) {
        val r = (p shr 16 and 255) / 255f
        val g = (p shr 8 and 255) / 255f
        val b = (p and 255) / 255f
        val weight = 0.05f + (maxOf(r, g, b) - minOf(r, g, b))
        sum[0] += r * weight
        sum[1] += g * weight
        sum[2] += b * weight
        sum[3] += weight
    }
    val (r, g, b) = sum.take(3).map { it / sum[3] }
    val light = 0.2126f * r + 0.7152f * g + 0.0722f * b
    val down = if (light > 0.16f) 0.16f / light else 1f
    return Color((r * down).coerceIn(0f, 1f), (g * down).coerceIn(0f, 1f), (b * down).coerceIn(0f, 1f))
}

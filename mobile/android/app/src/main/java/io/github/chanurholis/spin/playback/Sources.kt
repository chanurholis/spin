package io.github.chanurholis.spin.playback

import android.content.Context
import android.net.Uri
import androidx.annotation.OptIn
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.DataSource
import androidx.media3.datasource.DataSpec
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.datasource.TransferListener
import androidx.media3.exoplayer.hls.HlsMediaSource
import androidx.media3.exoplayer.source.MediaSource
import androidx.media3.exoplayer.source.ProgressiveMediaSource
import uniffi.spin_core.AudioStream
import uniffi.spin_core.StreamKind
import java.io.File

/** What ExoPlayer plays an address the core found with. */
@OptIn(UnstableApi::class)
fun mediaSource(context: Context, stream: AudioStream, item: MediaItem): MediaSource {
    val http = DefaultHttpDataSource.Factory()
        .setConnectTimeoutMs(10_000)
        .setReadTimeoutMs(15_000)
        .setAllowCrossProtocolRedirects(false)
    stream.userAgent?.let(http::setUserAgent)
    return when (stream.kind) {
        StreamKind.LOCAL -> ProgressiveMediaSource.Factory(DefaultDataSource.Factory(context))
            .createMediaSource(item.buildUpon().setUri(Uri.fromFile(File(stream.url))).build())
        StreamKind.HLS -> HlsMediaSource.Factory(http).setAllowChunklessPreparation(true)
            .createMediaSource(item.buildUpon().setUri(stream.url).build())
        StreamKind.FILE -> ProgressiveMediaSource.Factory { PiecewiseSource(http.createDataSource(), stream.size?.toLong()) }
            .createMediaSource(item.buildUpon().setUri(stream.url).build())
    }
}

/**
 * Reads a file a piece at a time. YouTube's servers hold back a request for the whole of a
 * song to about the speed it plays at, so a seek or a weak connection would stall; pieces
 * of up to a megabyte come at full speed.
 */
@OptIn(UnstableApi::class)
private class PiecewiseSource(private val http: DataSource, private val size: Long?) : DataSource {
    private var spec: DataSpec? = null
    /** Where the next piece starts, and where reading ends if that's known. */
    private var at = 0L
    private var end = C.LENGTH_UNSET.toLong()
    /** What's left of the open piece; its length isn't always what was asked for. */
    private var opened = false
    private var pieceRead = 0L
    private var pieceAsked = 0L

    override fun addTransferListener(listener: TransferListener) = http.addTransferListener(listener)

    override fun open(dataSpec: DataSpec): Long {
        spec = dataSpec
        at = dataSpec.position
        end = when {
            dataSpec.length != C.LENGTH_UNSET.toLong() -> dataSpec.position + dataSpec.length
            size != null -> size
            else -> C.LENGTH_UNSET.toLong()
        }
        openPiece()
        return if (end == C.LENGTH_UNSET.toLong()) end else end - at
    }

    private fun openPiece() {
        val whole = checkNotNull(spec)
        pieceAsked = if (end == C.LENGTH_UNSET.toLong()) PIECE else minOf(PIECE, end - at)
        pieceRead = 0
        http.open(whole.buildUpon().setPosition(at).setLength(pieceAsked).build())
        opened = true
    }

    override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
        if (length == 0) return 0
        while (true) {
            if (end != C.LENGTH_UNSET.toLong() && at >= end) return C.RESULT_END_OF_INPUT
            if (!opened) openPiece()
            val got = http.read(buffer, offset, length)
            if (got != C.RESULT_END_OF_INPUT) {
                at += got
                pieceRead += got
                return got
            }
            closePiece()
            // A short piece is the file's last.
            if (pieceRead < pieceAsked) return C.RESULT_END_OF_INPUT
        }
    }

    private fun closePiece() {
        if (opened) {
            opened = false
            http.close()
        }
    }

    override fun getUri(): Uri? = spec?.uri

    override fun getResponseHeaders(): Map<String, List<String>> = http.responseHeaders

    override fun close() {
        closePiece()
        spec = null
    }

    private companion object {
        const val PIECE = 1L shl 20
    }
}

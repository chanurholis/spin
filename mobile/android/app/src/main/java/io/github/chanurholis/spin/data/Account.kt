package io.github.chanurholis.spin.data

import android.webkit.CookieManager
import android.webkit.WebStorage
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.github.chanurholis.spin.Graph
import io.github.chanurholis.spin.R
import kotlinx.coroutines.launch
import uniffi.spin_core.AccountInfo
import uniffi.spin_core.CoreException
import uniffi.spin_core.Rating
import uniffi.spin_core.Track
import uniffi.spin_core.isBandcamp

/** Who's signed in, and what they like. */
class Account(private val graph: Graph) {
    var signedIn by mutableStateOf(graph.core.isSignedIn())
        private set
    var info by mutableStateOf<AccountInfo?>(null)
        private set

    /** Changes with the sign-in, and with what a page of the library would show. */
    var version by mutableIntStateOf(0)
        private set
    private val ratings = mutableStateMapOf<String, Rating>()

    init {
        if (signedIn) {
            graph.scope.launch {
                try {
                    graph.core.refreshSession()
                } catch (_: CoreException) {
                    // Offline, or signed out elsewhere: the first page to need it says so.
                }
                loadInfo()
            }
        }
    }

    private suspend fun loadInfo() {
        info = try {
            graph.core.accountInfo()
        } catch (_: CoreException) {
            null
        }
    }

    suspend fun signIn(cookie: String) {
        graph.core.signIn(cookie)
        signedIn = true
        changed()
        ratings.clear()
        loadInfo()
    }

    fun signOut() {
        graph.core.signOut()
        // Or the next sign-in would find the account still there.
        CookieManager.getInstance().removeAllCookies(null)
        WebStorage.getInstance().deleteAllData()
        signedIn = false
        info = null
        ratings.clear()
        changed()
        graph.say(R.string.signed_out)
    }

    fun changed() {
        graph.pages.clear()
        version++
    }

    fun rating(track: Track): Rating? = ratings[track.id]

    /** Asks for a song's rating, once. */
    fun wantRating(track: Track) {
        if (!signedIn || isBandcamp(track.id) || track.id in ratings) return
        graph.scope.launch {
            try {
                ratings[track.id] = graph.core.rating(track)
            } catch (_: CoreException) {
            }
        }
    }

    fun rate(track: Track, rating: Rating) {
        if (!signedIn) return graph.say(R.string.sign_in_needed)
        val before = ratings[track.id] ?: Rating.NONE
        ratings[track.id] = rating
        graph.scope.launch {
            try {
                graph.core.rate(track, rating)
            } catch (e: CoreException) {
                ratings[track.id] = before
                graph.say(e)
            }
        }
    }
}

package io.github.chanurholis.spin.ui.pages

import android.annotation.SuppressLint
import android.graphics.Bitmap
import android.webkit.CookieManager
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.viewinterop.AndroidView
import io.github.chanurholis.spin.LocalGraph
import io.github.chanurholis.spin.R
import io.github.chanurholis.spin.ui.Line
import io.github.chanurholis.spin.ui.LocalNav
import io.github.chanurholis.spin.ui.PageHead
import io.github.chanurholis.spin.ui.Spinner
import io.github.chanurholis.spin.ui.theme.Type
import io.github.chanurholis.spin.ui.theme.palette
import kotlinx.coroutines.launch
import uniffi.spin_core.CoreException
import uniffi.spin_core.hasSession
import uniffi.spin_core.isSignedInPage
import uniffi.spin_core.signInUrl

/** The cookies the signed-in page has are the session, as in a browser. */
private const val MUSIC = "https://music.youtube.com"

/**
 * Google's own sign-in page. Spin never sees the password: once YouTube Music itself
 * opens, its cookies are the session, and they stay on the phone, encrypted.
 */
@SuppressLint("SetJavaScriptEnabled")
@Composable
fun SignInPage() {
    val graph = LocalGraph.current
    val nav = LocalNav.current
    var checking by remember { mutableStateOf(false) }
    var web by remember { mutableStateOf<WebView?>(null) }

    fun look(url: String) {
        if (checking || !isSignedInPage(url)) return
        val cookie = CookieManager.getInstance().getCookie(MUSIC) ?: return
        if (!hasSession(cookie)) return
        checking = true
        graph.scope.launch {
            try {
                graph.account.signIn(cookie)
                nav.back()
            } catch (e: CoreException) {
                graph.say(e)
                checking = false
                web?.loadUrl(signInUrl())
            }
        }
    }
    BackHandler(!checking && web?.canGoBack() == true) { web?.goBack() }
    Column(Modifier.fillMaxSize()) {
        PageHead(stringResource(R.string.sign_in_title), back = true)
        Box(Modifier.weight(1f).fillMaxWidth()) {
            AndroidView(
                { context ->
                    WebView(context).apply {
                        settings.javaScriptEnabled = true
                        settings.domStorageEnabled = true
                        // Google turns away a browser that says it's inside an app.
                        settings.userAgentString = settings.userAgentString.replace("; wv)", ")").replace(Regex(" Version/[0-9.]+"), "")
                        CookieManager.getInstance().setAcceptCookie(true)
                        webViewClient = object : WebViewClient() {
                            override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) = look(url)
                            override fun onPageFinished(view: WebView, url: String) = look(url)
                        }
                        loadUrl(signInUrl())
                        web = this
                    }
                },
                Modifier.fillMaxSize(),
                onRelease = {
                    web = null
                    it.destroy()
                },
            )
            if (checking) {
                Column(
                    Modifier.fillMaxSize().background(palette.ground),
                    Arrangement.Center,
                    Alignment.CenterHorizontally,
                ) {
                    Spinner()
                    Line(stringResource(R.string.sign_in_checking), Type.body, color = palette.dim)
                }
            }
        }
    }
}

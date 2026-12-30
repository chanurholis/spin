//! The account: signing in, the library, and what a listener changes in it.

use super::*;
use crate::ytm;

/// The page a sign-in starts from, in a web view. It has ended when the view lands on a
/// page [`is_signed_in_page`] knows and its cookies for youtube.com hold `SAPISID`.
#[uniffi::export]
pub fn sign_in_url() -> String {
    "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F".to_owned()
}

#[uniffi::export]
pub fn is_signed_in_page(url: String) -> bool {
    url::Url::parse(&url).is_ok_and(|u| u.scheme() == "https" && u.host_str() == Some("music.youtube.com"))
}

/// Whether a Cookie header for youtube.com is a signed-in one.
#[uniffi::export]
pub fn has_session(cookie: String) -> bool {
    cookie.split(';').any(|c| c.trim().split_once('=').is_some_and(|(k, v)| matches!(k, "SAPISID" | "__Secure-1PAPISID") && !v.is_empty()))
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AccountInfo {
    pub name: Option<String>,
    pub photo: Option<String>,
    pub premium: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibraryKind {
    Playlists,
    Albums,
    Artists,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Rating {
    Like,
    Dislike,
    None,
}

/// The playlist Liked Music is.
#[uniffi::export]
pub fn liked_music() -> String {
    "LM".to_owned()
}

/// The list of the library's songs, a playlist to `playlist`.
#[uniffi::export]
pub fn library_songs() -> String {
    ytm::LIBRARY_SONGS.to_owned()
}

impl Shared {
    /// Whether the account has Premium. Asked once per sign-in; a check that fails is
    /// asked again the next time.
    pub(super) async fn has_premium(&self) -> bool {
        let Some(session) = self.api.account() else { return false };
        let epoch = self.api.epoch();
        let mut known = self.premium.lock().await;
        if let Some((_, premium)) = known.filter(|(of, _)| *of == epoch) {
            return premium;
        }
        match session.is_premium(&proxy::http()).await {
            Ok(premium) => {
                *known = Some((epoch, premium));
                premium
            }
            Err(e) => {
                log::warn!("Premium check failed: {e:#}");
                false
            }
        }
    }

    async fn sign_in(&self, cookie: &str) -> anyhow::Result<()> {
        let session = self.api.session_from_cookie(cookie).await?;
        anyhow::ensure!(self.api.sign_in(session), "the sign-in couldn't be saved on this phone");
        ytm::forget_library_toggles();
        ytm::forget_speed_dial();
        // Ready before the first Premium song, which would wait for it.
        if self.has_premium().await
            && let Err(e) = self.solver.warm(&proxy::http()).await
        {
            log::warn!("solver warm-up failed: {e:#}");
        }
        Ok(())
    }

    fn sign_out(&self) {
        self.api.sign_out();
        ytm::forget_library_toggles();
        ytm::forget_speed_dial();
    }
}

#[uniffi::export]
impl SpinCore {
    pub fn is_signed_in(&self) -> bool {
        self.shared.signed_in()
    }

    /// Takes the web view's Cookie header for youtube.com, once it's a signed-in one.
    pub async fn sign_in(&self, cookie: String) -> Result<(), CoreError> {
        let s = self.shared.clone();
        run(async move { s.sign_in(&cookie).await }).await
    }

    /// Forgets the account here. The app clears its web view's cookies itself.
    pub fn sign_out(&self) {
        self.shared.sign_out();
    }

    /// Fresh cookies from Google, as an open YouTube tab gets them. The app asks when it
    /// comes to the front, and every ten minutes while it plays.
    pub async fn refresh_session(&self) -> Result<(), CoreError> {
        let s = self.shared.clone();
        run(async move {
            match s.api.rotate().await {
                Err(e) if e.is::<webmusic::Revoked>() => {
                    s.sign_out();
                    Err(e)
                }
                r => {
                    s.api.ensure_visitor().await;
                    r
                }
            }
        })
        .await
    }

    pub async fn account_info(&self) -> Result<AccountInfo, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let ((name, photo), premium) = tokio::join!(async { ytm::account(&s.api).await.unwrap_or_default() }, s.has_premium());
            Ok(AccountInfo { name, photo: photo.map(|url| model::sized(&url, 192)), premium })
        })
        .await
    }

    pub async fn library(&self, kind: LibraryKind) -> Result<Vec<Tile>, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let cards = match kind {
                LibraryKind::Playlists => ytm::saved_playlists(&s.api).await?,
                LibraryKind::Albums => ytm::saved_albums(&s.api).await?,
                LibraryKind::Artists => ytm::subscribed_artists(&s.api).await?,
            };
            Ok(tiles(&cards))
        })
        .await
    }

    /// What the account played, newest first. Signed out, `local_history` has this phone's.
    pub async fn history(&self) -> Result<Vec<Track>, CoreError> {
        let s = self.shared.clone();
        run(async move { Ok(tracks(&ytm::history(&s.api).await?)) }).await
    }

    pub async fn rating(&self, track: Track) -> Result<Rating, CoreError> {
        let s = self.shared.clone();
        run(async move {
            Ok(match ytm::song_rating(&s.api, track.stands_for.as_deref().unwrap_or(&track.id)).await? {
                Some(ytm::SongRating::Like) => Rating::Like,
                Some(ytm::SongRating::Dislike) => Rating::Dislike,
                _ => Rating::None,
            })
        })
        .await
    }

    pub async fn rate(&self, track: Track, rating: Rating) -> Result<(), CoreError> {
        let s = self.shared.clone();
        run(async move {
            // A video liked on YouTube shows as its song: the like is the video's.
            let id = track.stands_for.as_deref().unwrap_or(&track.id);
            match rating {
                Rating::Dislike => ytm::dislike(&s.api, id).await,
                _ => ytm::set_like(&s.api, id, rating == Rating::Like).await,
            }
        })
        .await
    }

    /// The new playlist's id.
    pub async fn create_playlist(&self, title: String, songs: Vec<String>) -> Result<String, CoreError> {
        let s = self.shared.clone();
        run(async move { ytm::create_playlist_with(&s.api, &title, &songs).await }).await
    }

    /// False when the playlist has the one song asked for already. Of several, the ones it
    /// has are left out.
    pub async fn add_to_playlist(&self, playlist: String, songs: Vec<String>) -> Result<bool, CoreError> {
        let s = self.shared.clone();
        let duplicates = if songs.len() == 1 { ytm::Duplicates::Ask } else { ytm::Duplicates::Skip };
        run(async move { ytm::add_videos(&s.api, &playlist, &songs, duplicates).await }).await
    }

    pub async fn remove_from_playlist(&self, playlist: String, rows: Vec<ListRow>) -> Result<(), CoreError> {
        let s = self.shared.clone();
        run(async move {
            let items: Vec<(String, String)> = rows.into_iter().map(|r| (r.track.id, r.set_id.unwrap_or_default())).collect();
            ytm::remove_videos(&s.api, &playlist, &items).await
        })
        .await
    }

    pub async fn delete_playlist(&self, playlist: String) -> Result<(), CoreError> {
        let s = self.shared.clone();
        run(async move { ytm::delete_playlist(&s.api, &playlist).await }).await
    }

    pub async fn set_subscribed(&self, channel_id: String, on: bool) -> Result<(), CoreError> {
        let s = self.shared.clone();
        run(async move { ytm::set_subscribed(&s.api, &channel_id, on).await }).await
    }

    /// Saves an album or a playlist to the library, by its page's `save_id`.
    pub async fn save_to_library(&self, save_id: String, on: bool) -> Result<(), CoreError> {
        let s = self.shared.clone();
        run(async move { ytm::save_collection(&s.api, &save_id, on).await }).await
    }
}

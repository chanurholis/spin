//! Where a song's audio is, and telling the account and ListenBrainz it was heard.

use std::sync::Mutex;
use std::time::Instant;

use super::*;
use crate::innertube::{Stream, Want};
use crate::sources::{Purpose, bandcamp};
use crate::{unix_secs, ytm};

/// Only a signed-in player gets the song, and nobody is signed in.
#[derive(Debug)]
pub(super) struct NeedsAccount;

impl std::fmt::Display for NeedsAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("sign in to play this song")
    }
}

impl std::error::Error for NeedsAccount {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum StreamKind {
    /// A file on this phone: `url` is its path.
    Local,
    File,
    /// An HLS playlist, for the system's player.
    Hls,
}

/// Which way a stream was found, to leave out if it won't play (`resolve`'s `without`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum StreamOrigin {
    Download,
    /// Bandcamp, for its own songs or as a source for YouTube Music's.
    Bandcamp,
    /// The signed-in web player.
    Account,
    /// YouTube's HLS audio.
    Hls,
    /// YouTube's plain files.
    Files,
    /// The player that has Made for Kids songs.
    Kids,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AudioStream {
    pub kind: StreamKind,
    pub origin: StreamOrigin,
    pub url: String,
    /// The server gives the file to the client it was made for only.
    pub user_agent: Option<String>,
    /// The song's length. What a system player reads from YouTube's files can be twice it.
    pub duration_ms: Option<u64>,
    /// Bytes, for a file asked for in ranges.
    pub size: Option<u64>,
    /// What to turn the song down (or up, below 0) by for songs to sound as loud, in dB.
    pub loudness_db: Option<f32>,
    /// "AAC", "Opus" or "MP3", with kbps where it's known.
    pub codec: String,
    pub kbps: Option<u32>,
}

/// An age-restricted or Premium-only song: the player says so in words, not a code.
fn needs_account(e: &anyhow::Error) -> bool {
    let msg = e.to_string();
    msg.contains("LOGIN_REQUIRED") || msg.contains("Premium")
}

/// "Sign in to confirm you're not a bot": about this visitor or address, not the song.
fn bot_check(e: &anyhow::Error) -> bool {
    refused(e).is_some_and(|r| r.status == "LOGIN_REQUIRED" && r.reason.to_ascii_lowercase().contains("not a bot"))
}

fn not_available(e: &anyhow::Error) -> bool {
    refused(e).is_some_and(|r| matches!(r.status.as_str(), "ERROR" | "UNPLAYABLE"))
}

fn file(s: Stream, user_agent: &str, origin: StreamOrigin) -> AudioStream {
    let measured = (s.size > 0 && s.duration_ms > 0).then(|| s.size * 8 / s.duration_ms);
    AudioStream {
        kind: StreamKind::File,
        origin,
        url: s.url,
        user_agent: Some(user_agent.to_owned()),
        duration_ms: Some(s.duration_ms).filter(|&d| d > 0),
        size: Some(s.size).filter(|&s| s > 0),
        loudness_db: s.loudness_db,
        codec: if s.opus { "Opus" } else { "AAC" }.to_owned(),
        kbps: s.bitrate.map(|b| b / 1000).or(measured).map(|k| k as u32),
    }
}

impl Shared {
    /// A song's audio, by the quickest way that has it. `without`: the ways that were
    /// tried for it and wouldn't play. A download (`saving`) is a file, and AAC, which
    /// both phones play.
    pub(super) async fn resolve(&self, track: &Track, without: &[StreamOrigin], saving: bool) -> anyhow::Result<AudioStream> {
        let id = track.id.as_str();
        let left = |o: StreamOrigin| !without.contains(&o);
        if !saving
            && left(StreamOrigin::Download)
            && let Some((path, duration)) = self.downloads.file(id)
        {
            let codec = if path.ends_with(".mp3") { "MP3" } else { "AAC" };
            return Ok(AudioStream { kind: StreamKind::Local, origin: StreamOrigin::Download, url: path, user_agent: None, duration_ms: duration.map(|d| u64::from(d) * 1000), size: None, loudness_db: None, codec: codec.to_owned(), kbps: None });
        }
        if bandcamp::is_id(id) {
            let found = bandcamp::found(id, |_| !left(StreamOrigin::Bandcamp)).await;
            return found.map(from_source).ok_or_else(|| anyhow::anyhow!("Bandcamp doesn't play this song"));
        }
        if left(StreamOrigin::Bandcamp)
            && let Some(song) = sources::song(&track.clone().into())
        {
            let purpose = if saving { Purpose::Download } else { Purpose::Play };
            if let Some(found) = sources::find_but(&song.title, &song.artists, song.duration, purpose, |_| false, Some(id)).await {
                return Ok(from_source(found));
            }
        }
        let want = if saving || self.aac_only { Want::Aac } else { Want::Play };
        if left(StreamOrigin::Account) && self.high_quality.load(Ordering::Relaxed) && self.has_premium().await {
            match self.account_stream(id, want).await {
                Ok(s) => return Ok(s),
                Err(e) => log::warn!("{id}: high quality failed ({e:#}); using standard quality"),
            }
        }
        // AVPlayer reads HLS better than YouTube's files. Media3 takes the files first.
        let mut ways = vec![StreamOrigin::Files, StreamOrigin::Hls];
        if self.aac_only {
            ways.reverse();
        }
        let mut last = None;
        for way in ways.into_iter().filter(|&w| left(w) && !(saving && w == StreamOrigin::Hls)) {
            let answer = match way {
                StreamOrigin::Hls => self.hls(id).await,
                _ => self.files(id, want).await,
            };
            match answer {
                Ok(s) => return Ok(s),
                // The other anonymous way would hear the same.
                Err(e) if needs_account(&e) || not_available(&e) => {
                    last = Some(e);
                    break;
                }
                Err(e) => {
                    log::warn!("{id}: {way:?} failed: {e:#}");
                    last = Some(e);
                }
            }
        }
        if let Some(e) = &last {
            log::info!("{id}: no anonymous player has it: {e:#}");
        }
        let locked = last.as_ref().is_some_and(needs_account);
        if locked && !self.signed_in() {
            anyhow::bail!(NeedsAccount);
        }
        if left(StreamOrigin::Account) && self.signed_in() {
            match self.account_stream(id, want).await {
                Ok(s) => return Ok(s),
                Err(e) => log::warn!("{id}: the signed-in player failed: {e:#}"),
            }
        }
        // Last, so the others don't wait for it: it plays Made for Kids songs.
        if left(StreamOrigin::Kids) && !locked {
            let visitor = self.api.visitor_data(false).await?;
            match innertube::ios_producer_audio_stream(&proxy::http(), id, &visitor).await {
                Ok(s) => return Ok(file(s, innertube::IOS_PRODUCER_UA, StreamOrigin::Kids)),
                Err(e) => log::info!("{id}: the Kids player can't either: {e:#}"),
            }
        }
        Err(last.unwrap_or_else(|| anyhow::anyhow!("{}", crate::tr!("backend-stream-refused"))))
    }

    async fn account_stream(&self, id: &str, want: Want) -> anyhow::Result<AudioStream> {
        let session = self.api.account().ok_or(NeedsAccount)?;
        Ok(match session.audio_stream(&proxy::http(), &self.solver, id, want).await? {
            webmusic::Audio::YouTube(s) => file(s, webmusic::UA, StreamOrigin::Account),
            // A podcast's own file, on its host's server.
            webmusic::Audio::Feed(f) => AudioStream {
                kind: StreamKind::File,
                origin: StreamOrigin::Account,
                url: f.url,
                user_agent: Some(webmusic::UA.to_owned()),
                duration_ms: Some(f.duration_ms).filter(|&d| d > 0),
                size: None,
                loudness_db: None,
                codec: "MP3".to_owned(),
                kbps: None,
            },
        })
    }

    /// Whether an anonymous player is worth asking again as a new visitor: a stale or
    /// flagged visitor id is the usual cause of a failure.
    fn worth_a_retry(e: &anyhow::Error) -> bool {
        let retry = bot_check(e) || !needs_account(e) && !not_available(e);
        if retry {
            log::info!("{e:#}; asking again as a new visitor");
        }
        retry
    }

    async fn files(&self, id: &str, want: Want) -> anyhow::Result<AudioStream> {
        let http = proxy::http();
        let s = match innertube::audio_stream(&http, id, &self.api.visitor_data(false).await?, want).await {
            Err(e) if Self::worth_a_retry(&e) => innertube::audio_stream(&http, id, &self.api.visitor_data(true).await?, want).await?,
            answer => answer?,
        };
        Ok(file(s, innertube::UA, StreamOrigin::Files))
    }

    async fn hls(&self, id: &str) -> anyhow::Result<AudioStream> {
        let http = proxy::http();
        let list = match innertube::hls_playlist(&http, id, &self.api.visitor_data(false).await?).await {
            Err(e) if Self::worth_a_retry(&e) => innertube::hls_playlist(&http, id, &self.api.visitor_data(true).await?).await?,
            answer => answer?,
        };
        Ok(AudioStream {
            kind: StreamKind::Hls,
            origin: StreamOrigin::Hls,
            url: list.url,
            user_agent: Some(innertube::UA.to_owned()),
            duration_ms: list.duration_ms,
            size: None,
            loudness_db: list.loudness_db,
            codec: "AAC".to_owned(),
            kbps: Some(128),
        })
    }
}

fn from_source(f: sources::Found) -> AudioStream {
    AudioStream {
        kind: StreamKind::File,
        origin: StreamOrigin::Bandcamp,
        url: f.url,
        user_agent: None,
        duration_ms: f.duration.map(|d| u64::from(d) * 1000),
        size: None,
        loudness_db: None,
        codec: f.codec.unwrap_or_default().to_uppercase(),
        kbps: f.bitrate,
    }
}

// ---- what was heard ----

/// The song playing, as far as it has been told of.
#[derive(Default)]
pub(super) struct Listening {
    now: Mutex<Option<Heard>>,
}

struct Heard {
    track: Track,
    epoch: u64,
    started: Instant,
    started_at: u64,
    /// The seconds reported up to, and when the next report is due (by `started`).
    from: f64,
    due: f64,
    /// Where it was when last told, and when that was.
    at: (f64, Instant),
    flush_at: std::collections::VecDeque<u64>,
    watch: Option<Arc<ytm::Watchtime>>,
    /// Told to ListenBrainz.
    listened: bool,
}

/// When a play counts as a listen: half of the song or four minutes, of one that runs
/// at least half a minute.
pub(super) fn counts(position: f64, duration: Option<u32>) -> bool {
    duration.is_some_and(|d| d >= 30 && position >= (f64::from(d) / 2.0).min(240.0))
}

fn listen(track: &Track, at: u64) -> listenbrainz::Listen {
    listenbrainz::Listen {
        artist: track.artist_line.clone(),
        track: track.title.clone(),
        album: track.album.as_ref().map(|a| a.name.clone()),
        duration: track.duration,
        timestamp: at as i64,
        video_id: track.id.clone(),
    }
}

impl Shared {
    fn report(self: &Arc<Self>, watch: Arc<ytm::Watchtime>, from: f64, to: f64, elapsed: f64, last: bool) {
        let s = self.clone();
        RUNTIME.spawn(async move {
            if let Err(e) = ytm::report_watchtime(&s.api, &watch, from, to, elapsed, last).await {
                log::warn!("couldn't report listening time: {e:#}");
            }
        });
    }

    /// The song that was playing is over, or left at `position`.
    fn close(self: &Arc<Self>, h: Heard, position: f64) {
        if let Some(watch) = h.watch.filter(|_| h.epoch == self.api.epoch()) {
            self.report(watch, h.from, position.max(h.from), h.started.elapsed().as_secs_f64(), true);
        }
    }

    fn started(self: &Arc<Self>, track: Track, left_at: f64) {
        self.keep.played(&track);
        let heard = Heard { track: track.clone(), epoch: self.api.epoch(), started: Instant::now(), started_at: unix_secs(), from: 0.0, at: (0.0, Instant::now()), due: f64::INFINITY, flush_at: Default::default(), watch: None, listened: false };
        if let Some(before) = self.listening.now.lock().unwrap().replace(heard) {
            self.close(before, left_at);
        }
        if listenbrainz::user().is_some() && !track.artist_line.is_empty() {
            RUNTIME.spawn(listenbrainz::now_playing(&proxy::http(), &listen(&track, unix_secs())));
        }
        if !self.signed_in() || bandcamp::is_id(&track.id) {
            return;
        }
        let s = self.clone();
        RUNTIME.spawn(async move {
            // YouTube leaves the address to report to out without the player's timestamp.
            let sts = s.solver.player(&proxy::http()).await.ok().map(|p| p.sts);
            match ytm::report_play(&s.api, &track.id, sts).await {
                Ok(watch) => {
                    if let Some(h) = s.listening.now.lock().unwrap().as_mut().filter(|h| h.track.id == track.id) {
                        h.flush_at = watch.flush_at.iter().copied().collect();
                        h.due = h.flush_at.pop_front().unwrap_or(watch.flush_every) as f64;
                        h.watch = Some(Arc::new(watch));
                    }
                }
                Err(e) => log::warn!("couldn't report the play of {}: {e:#}", track.id),
            }
        });
    }

    fn heard(self: &Arc<Self>, position: f64) {
        let mut now = self.listening.now.lock().unwrap();
        let Some(h) = now.as_mut() else { return };
        // Sought: what was heard ends where it was, and starts again where it is now. Told
        // apart from playing by the clock, with room for up to double speed.
        let (was, when) = std::mem::replace(&mut h.at, (position, Instant::now()));
        let stretch = position - was;
        if stretch < -1.0 || stretch > when.elapsed().as_secs_f64() * 2.0 + 2.0 {
            if let Some(watch) = h.watch.clone().filter(|_| h.epoch == self.api.epoch() && was > h.from) {
                self.report(watch, h.from, was, h.started.elapsed().as_secs_f64(), false);
            }
            h.from = position;
        }
        let elapsed = h.started.elapsed().as_secs_f64();
        if elapsed >= h.due
            && let Some(watch) = h.watch.clone().filter(|_| h.epoch == self.api.epoch())
        {
            h.due = h.flush_at.pop_front().map_or(h.due + watch.flush_every as f64, |s| s as f64);
            if position > h.from {
                self.report(watch, h.from, position, elapsed, false);
                h.from = position;
            }
        }
        if !h.listened && counts(position, h.track.duration) {
            h.listened = true;
            if listenbrainz::user().is_some() && !h.track.artist_line.is_empty() {
                RUNTIME.spawn(listenbrainz::listen(&proxy::http(), listen(&h.track, h.started_at)));
            }
        }
    }
}

#[uniffi::export]
impl SpinCore {
    /// Where to play a song from. When it won't play, ask again with that answer's
    /// `origin` added to `without`; an address goes stale too, after some hours.
    pub async fn resolve(&self, track: Track, without: Vec<StreamOrigin>) -> Result<AudioStream, CoreError> {
        let s = self.shared.clone();
        run(async move { s.resolve(&track, &without, false).await }).await
    }

    /// A song started playing; the one before it, if any, was left at `left_at` seconds.
    /// The song goes into this phone's history, the account's, and ListenBrainz.
    pub fn play_started(&self, track: Track, left_at: f64) {
        self.shared.started(track, left_at);
    }

    /// Where the song is (seconds), about every five seconds while it plays.
    pub fn play_progress(&self, position: f64) {
        self.shared.heard(position);
    }

    /// Nothing plays any more; the song was left at `position` seconds.
    pub fn play_ended(&self, position: f64) {
        let last = self.shared.listening.now.lock().unwrap().take();
        if let Some(h) = last {
            self.shared.close(h, position);
        }
    }

    /// The name of the ListenBrainz account listens go to, if there is one.
    pub fn listenbrainz_user(&self) -> Option<String> {
        listenbrainz::user()
    }

    /// Connects ListenBrainz (an empty `server` is listenbrainz.org) with the account's
    /// user token, and gives back its name.
    pub async fn connect_listenbrainz(&self, server: String, token: String) -> Result<String, CoreError> {
        run(async move { listenbrainz::connect(&proxy::http(), &server, &token).await }).await
    }

    pub fn disconnect_listenbrainz(&self) {
        listenbrainz::sign_out();
    }
}

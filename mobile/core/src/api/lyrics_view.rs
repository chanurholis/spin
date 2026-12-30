//! Lyrics as the apps draw them, and naming the song that's playing around the phone.

use std::collections::HashMap;

use super::*;
use crate::lyrics::{Provider, Sync};
use crate::recognize::{Problem, shazam, signature::Signature};
use crate::ytm;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LyricTiming {
    /// Not timed: the words only.
    Plain,
    Line,
    Word,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LyricWord {
    pub start_ms: i32,
    pub end_ms: i32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LyricLine {
    pub start_ms: i32,
    pub end_ms: i32,
    pub text: String,
    /// The line in timed pieces, for lyrics timed by word. A piece that ends a word
    /// carries its space.
    pub words: Vec<LyricWord>,
    /// What's sung behind the line.
    pub background: Vec<LyricWord>,
    /// Sung by the second voice, drawn at the other side.
    pub other_voice: bool,
    /// A stretch nobody sings over.
    pub instrumental: bool,
    pub romanization: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SongLyrics {
    pub timing: LyricTiming,
    pub lines: Vec<LyricLine>,
    pub source: String,
    /// Where the source asks to be credited.
    pub source_url: Option<String>,
    pub songwriters: Vec<String>,
}

fn view(l: &lyrics::Lyrics) -> SongLyrics {
    let words = |parts: &[lyrics::Part], bg: bool| -> Vec<LyricWord> {
        parts.iter().filter(|p| p.bg == bg).map(|p| LyricWord { start_ms: p.start, end_ms: p.start + p.dur, text: p.text.clone() }).collect()
    };
    // The line's own words: what's sung behind it is drawn apart.
    let sung = |x: &lyrics::Line| {
        let own: String = x.parts.iter().filter(|p| !p.bg).map(|p| p.text.as_str()).collect();
        if own.trim().is_empty() { x.text.trim().to_owned() } else { own.split_whitespace().collect::<Vec<_>>().join(" ") }
    };
    let lines = l.lines.iter().map(|x| LyricLine {
        start_ms: x.start,
        end_ms: x.end(),
        text: sung(x),
        words: words(&x.parts, false),
        background: words(&x.parts, true),
        other_voice: x.agent.as_deref() == Some("v2"),
        instrumental: x.instrumental,
        romanization: x.romanization.clone(),
    });
    SongLyrics {
        timing: match l.sync {
            Sync::None => LyricTiming::Plain,
            Sync::Line => LyricTiming::Line,
            Sync::Word => LyricTiming::Word,
        },
        lines: lines.collect(),
        source: l.provider.name().to_owned(),
        source_url: l.unison.as_ref().map(|u| u.song_url()),
        songwriters: l.songwriters.clone(),
    }
}

/// What a listen around the phone heard.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum Recognized {
    Nothing,
    /// A song YouTube Music has.
    Song { track: Track },
    /// Its name is known, and nothing on YouTube Music is surely it.
    Named { title: String, artist: String, nearest: Option<Track> },
}

/// Samples a second [`SpinCore::recognize`] takes: one channel, -1 to 1.
#[uniffi::export]
pub fn recognize_sample_rate() -> u32 {
    crate::recognize::signature::SAMPLE_RATE
}

#[uniffi::export]
impl SpinCore {
    /// The best lyrics there are for a song, or none.
    pub async fn lyrics(&self, track: Track) -> Result<Option<SongLyrics>, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let t = plain(track);
            let artist = t.artist_line();
            let (bare_song, main_artist) = ytm::lyrics_names(&t);
            let query = lyrics::Query { video_id: &t.id, song: &t.title, artist: &artist, album: t.album.as_ref().map(|a| a.name.as_str()), duration: t.duration, bare_song: &bare_song, main_artist: &main_artist };
            let set = s.lyrics.fetch(&query, ytm::lyrics(&s.api, &t.id)).await?;
            // The desktop's order as it comes: NetEase is off there until it's switched on.
            let order = Provider::ALL.map(|p| (p, !p.is_netease()));
            let best = lyrics::choose(&order, &HashMap::new(), &t.id, &set);
            Ok(best.and_then(|p| set.get(p)).map(view))
        })
        .await
    }

    /// Names a song from a few seconds of it (about six do). Nothing of the recording
    /// leaves the phone but a signature of its loudest frequencies.
    pub async fn recognize(&self, samples: Vec<f32>) -> Result<Recognized, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let signature = tokio::task::spawn_blocking(move || Signature::from_samples(&samples)).await?;
            let heard = match shazam::identify(&proxy::http(), &signature).await {
                Ok(Some(heard)) => heard,
                Ok(None) => return Ok(Recognized::Nothing),
                Err(Problem::RateLimited(until)) => anyhow::bail!("{}", crate::tr!("recognize-rate-limited", secs = until.saturating_duration_since(std::time::Instant::now()).as_secs().max(1))),
                Err(Problem::Offline) => anyhow::bail!("{}", crate::tr!("recognize-offline")),
                Err(Problem::NoAnswer) => anyhow::bail!("{}", crate::tr!("recognize-no-answer")),
            };
            Ok(match ytm::recognized_song(&s.api, &heard.title, &heard.artist).await {
                Ok(Ok(track)) => Recognized::Song { track: (&track).into() },
                Ok(Err(nearest)) => Recognized::Named { title: heard.title, artist: heard.artist, nearest: nearest.as_ref().map(Into::into) },
                Err(e) => {
                    log::warn!("recognize: looking it up failed: {e:#}");
                    Recognized::Named { title: heard.title, artist: heard.artist, nearest: None }
                }
            })
        })
        .await
    }
}

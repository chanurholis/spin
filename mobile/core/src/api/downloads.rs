//! Songs saved to play offline: the file, its cover, and the list of them.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, RwLock};

use sha1::{Digest, Sha1};
use tokio::io::AsyncWriteExt;

use super::*;
use crate::model::Track as Plain;

/// Asked for this much at a time: YouTube slows a file asked for whole down to about the
/// speed it plays at.
const PIECE: u64 = 1024 * 1024;
const AT_ONCE: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum DownloadState {
    Waiting,
    Running,
    Done,
    Failed,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Download {
    pub track: Track,
    pub state: DownloadState,
    /// 0 to 1.
    pub progress: f32,
    /// Bytes on the phone, once done.
    pub size: u64,
    pub reason: Option<String>,
}

/// Told as downloads move along, from the core's threads.
#[uniffi::export(with_foreign)]
pub trait DownloadListener: Send + Sync {
    fn changed(&self, download: Download);
    /// Nothing is waiting or running any more.
    fn idle(&self);
}

/// A saved song, as the list on disk has it.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Saved {
    track: Plain,
    file: String,
    #[serde(default)]
    cover: Option<String>,
    size: u64,
}

#[derive(Default)]
struct Queue {
    waiting: VecDeque<Track>,
    running: HashMap<String, tokio::task::AbortHandle>,
}

pub(super) struct Downloads {
    list_file: PathBuf,
    dir: PathBuf,
    /// Newest first.
    saved: Mutex<Vec<Saved>>,
    queue: Mutex<Queue>,
    listener: RwLock<Option<Arc<dyn DownloadListener>>>,
}

/// A song's file name without its ending. A Bandcamp id is an address, which no file can
/// be called.
fn stem(id: &str) -> String {
    if crate::jam::is_video_id(id) { id.to_owned() } else { format!("bc-{:x}", Sha1::digest(id)) }
}

impl Downloads {
    pub(super) fn load(data_dir: &Path, dir: PathBuf) -> Self {
        let list_file = data_dir.join("downloads.json");
        let mut saved: Vec<Saved> = std::fs::read(&list_file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        // Files the listener or the system took away.
        saved.retain(|s| dir.join(&s.file).is_file());
        Self { list_file, dir, saved: Mutex::new(saved), queue: Default::default(), listener: Default::default() }
    }

    /// Where a saved song's file is, and how long it runs.
    pub(super) fn file(&self, id: &str) -> Option<(String, Option<u32>)> {
        let saved = self.saved.lock().unwrap();
        let s = saved.iter().find(|s| s.track.id == id)?;
        let path = self.dir.join(&s.file);
        path.is_file().then(|| (path.to_string_lossy().into_owned(), s.track.duration))
    }

    fn change(&self, change: impl FnOnce(&mut Vec<Saved>)) {
        let mut list = self.saved.lock().unwrap();
        change(&mut list);
        if let Err(e) = serde_json::to_vec(&*list).map_err(Into::into).and_then(|b| crate::cache::write_atomic(&self.list_file, &b)) {
            log::warn!("{}: {e}", self.list_file.display());
        }
    }

    fn view(&self, s: &Saved) -> Download {
        let mut track = Track::from(&s.track);
        if let Some(cover) = &s.cover {
            // The saved cover, so it shows offline too.
            let url = format!("file://{}", self.dir.join(cover).display());
            track.artwork = Artwork { small: Some(url.clone()), medium: Some(url.clone()), large: Some(url), boxed: track.artwork.boxed };
        }
        Download { track, state: DownloadState::Done, progress: 1.0, size: s.size, reason: None }
    }

    fn tell(&self, d: Download) {
        if let Some(l) = self.listener.read().unwrap().clone() {
            l.changed(d);
        }
    }

    fn remove(&self, id: &str) {
        self.change(|list| {
            list.retain(|s| {
                let gone = s.track.id == id;
                if gone {
                    for f in std::iter::once(&s.file).chain(&s.cover) {
                        let _ = std::fs::remove_file(self.dir.join(f));
                    }
                }
                !gone
            });
        });
    }
}

fn underway(track: &Track, state: DownloadState, progress: f32) -> Download {
    Download { track: track.clone(), state, progress, size: 0, reason: None }
}

impl Shared {
    /// Starts what's waiting, as far as there's room.
    fn next_downloads(self: &Arc<Self>) {
        let mut q = self.downloads.queue.lock().unwrap();
        while q.running.len() < AT_ONCE {
            let Some(track) = q.waiting.pop_front() else { break };
            let s = self.clone();
            let id = track.id.clone();
            let task = RUNTIME.spawn(async move {
                let answer = s.save(&track).await;
                let told = match answer {
                    Ok(done) => done,
                    Err(e) => {
                        log::warn!("download of {}: {e:#}", track.id);
                        Download { reason: Some(CoreError::of(&e).to_string()), ..underway(&track, DownloadState::Failed, 0.0) }
                    }
                };
                s.downloads.tell(told);
                s.downloads.queue.lock().unwrap().running.remove(&track.id);
                s.next_downloads();
            });
            q.running.insert(id, task.abort_handle());
        }
        let idle = q.running.is_empty();
        drop(q);
        if idle && let Some(l) = self.downloads.listener.read().unwrap().clone() {
            l.idle();
        }
    }

    async fn save(&self, track: &Track) -> anyhow::Result<Download> {
        let d = &self.downloads;
        std::fs::create_dir_all(&d.dir)?;
        d.tell(underway(track, DownloadState::Running, 0.0));
        let mut without = Vec::new();
        let stem = stem(&track.id);
        let part = d.dir.join(format!("{stem}.part"));
        // The next way when one's file breaks off.
        let (stream, size) = loop {
            let stream = self.resolve(track, &without, true).await?;
            match fetch(&stream, &part, |p| d.tell(underway(track, DownloadState::Running, p))).await {
                Ok(size) => break (stream, size),
                Err(e) if without.len() < 4 => {
                    log::warn!("{} from {:?}: {e:#}", track.id, stream.origin);
                    without.push(stream.origin);
                }
                Err(e) => return Err(e),
            }
        };
        let file = format!("{stem}.{}", if stream.codec == "MP3" { "mp3" } else { "m4a" });
        std::fs::rename(&part, d.dir.join(&file))?;
        let cover = match &track.artwork.large {
            Some(url) => cover(url, &d.dir, &stem).await.inspect_err(|e| log::info!("cover of {}: {e:#}", track.id)).ok(),
            None => None,
        };
        let mut plain = Plain::from(track.clone());
        plain.duration = plain.duration.or(stream.duration_ms.map(|ms| (ms / 1000) as u32));
        let saved = Saved { track: plain, file, cover, size };
        let view = d.view(&saved);
        d.change(|list| {
            list.retain(|s| s.track.id != saved.track.id);
            list.insert(0, saved);
        });
        Ok(view)
    }
}

/// A stream's file into `to`, piece by piece. Returns its size.
async fn fetch(stream: &AudioStream, to: &Path, progress: impl Fn(f32)) -> anyhow::Result<u64> {
    let http = proxy::http();
    let mut out = tokio::fs::File::create(to).await?;
    let (mut at, mut total, mut told) = (0u64, stream.size, 0.0f32);
    while total.is_none_or(|t| at < t) {
        let end = total.map_or(at + PIECE, |t| (at + PIECE).min(t)) - 1;
        let mut req = http.get(&stream.url).header("Range", format!("bytes={at}-{end}"));
        if let Some(ua) = &stream.user_agent {
            req = req.header("User-Agent", ua);
        }
        let mut resp = req.send().await?.error_for_status()?;
        // A server that doesn't do ranges sends the whole file, once.
        let whole = resp.status() != reqwest::StatusCode::PARTIAL_CONTENT;
        anyhow::ensure!(!whole || at == 0, "the server stopped answering in pieces");
        let stated = if whole { resp.content_length() } else { resp.headers().get("Content-Range").and_then(|v| v.to_str().ok()?.rsplit('/').next()?.parse().ok()) };
        total = stated.or(total);
        let before = at;
        while let Some(bytes) = resp.chunk().await? {
            out.write_all(&bytes).await?;
            at += bytes.len() as u64;
            let p = total.map_or(0.0, |t| (at as f32 / t as f32).min(1.0));
            if p - told >= 0.02 {
                told = p;
                progress(p);
            }
        }
        if whole {
            break;
        }
        anyhow::ensure!(at > before, "the server sent an empty piece");
        // With no size stated, a short piece is the last.
        if total.is_none() && at - before < PIECE {
            break;
        }
    }
    out.flush().await?;
    anyhow::ensure!(at > 0 && total.is_none_or(|t| at >= t), "the file broke off at {at} of {total:?} bytes");
    Ok(at)
}

async fn cover(url: &str, dir: &Path, stem: &str) -> anyhow::Result<String> {
    let bytes = proxy::http().get(url).send().await?.error_for_status()?.bytes().await?;
    let name = format!("{stem}.img");
    crate::cache::write_atomic(&dir.join(&name), &bytes)?;
    Ok(name)
}

#[uniffi::export]
impl SpinCore {
    pub fn set_download_listener(&self, listener: Option<Arc<dyn DownloadListener>>) {
        *self.shared.downloads.listener.write().unwrap() = listener;
    }

    /// Saves songs, in order. Ones that are saved or on their way already are left out.
    pub fn download(&self, tracks: Vec<Track>) {
        let d = &self.shared.downloads;
        let new: Vec<Track> = {
            let mut q = d.queue.lock().unwrap();
            let mut new = Vec::new();
            for t in tracks {
                if d.file(&t.id).is_none() && !q.running.contains_key(&t.id) && !q.waiting.iter().any(|w| w.id == t.id) {
                    q.waiting.push_back(t.clone());
                    new.push(t);
                }
            }
            new
        };
        // Told outside the lock: a listener may ask for the list.
        for t in &new {
            d.tell(underway(t, DownloadState::Waiting, 0.0));
        }
        if !new.is_empty() {
            self.shared.next_downloads();
        }
    }

    /// Stops a download, or deletes a saved song.
    pub fn remove_download(&self, id: String) {
        let d = &self.shared.downloads;
        {
            let mut q = d.queue.lock().unwrap();
            q.waiting.retain(|t| t.id != id);
            if let Some(task) = q.running.remove(&id) {
                task.abort();
                let _ = std::fs::remove_file(d.dir.join(format!("{}.part", stem(&id))));
            }
        }
        d.remove(&id);
        self.shared.next_downloads();
    }

    /// Everything saved, newest first, after what's waiting or running.
    pub fn downloads(&self) -> Vec<Download> {
        let d = &self.shared.downloads;
        let waiting: Vec<Download> = d.queue.lock().unwrap().waiting.iter().map(|t| underway(t, DownloadState::Waiting, 0.0)).collect();
        waiting.into_iter().chain(d.saved.lock().unwrap().iter().map(|s| d.view(s))).collect()
    }

    pub fn is_downloaded(&self, id: String) -> bool {
        self.shared.downloads.file(&id).is_some()
    }
}

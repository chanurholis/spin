//! What stays on the phone: the turntable's record collection and what was played here.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::*;
use crate::model::{Card, Target, Track as Plain};

/// How many songs back the phone's own history goes.
const HISTORY: usize = 500;

/// What was in the player when the app was last seen, to carry on from: phones close apps
/// without asking.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SavedQueue {
    pub songs: Vec<Track>,
    pub index: u32,
    /// Seconds into the song.
    pub position: f64,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Resume {
    songs: Vec<Plain>,
    index: u32,
    position: f64,
}

pub(super) struct Keep {
    records: Kept<Card>,
    history: Kept<Plain>,
    /// One or none.
    resume: Kept<Resume>,
}

/// A list kept in a JSON file.
struct Kept<T> {
    file: PathBuf,
    list: Mutex<Vec<T>>,
}

impl<T: serde::Serialize + serde::de::DeserializeOwned> Kept<T> {
    fn load(file: PathBuf) -> Self {
        let list = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).inspect_err(|e| log::warn!("{}: {e}", file.display())).ok()).unwrap_or_default();
        Self { file, list: Mutex::new(list) }
    }

    fn change(&self, change: impl FnOnce(&mut Vec<T>)) {
        let mut list = self.list.lock().unwrap();
        change(&mut list);
        // Under the lock, so an older list is never written over a newer one.
        if let Err(e) = serde_json::to_vec(&*list).map_err(Into::into).and_then(|b| crate::cache::write_atomic(&self.file, &b)) {
            log::warn!("{}: {e}", self.file.display());
        }
    }
}

impl Keep {
    pub(super) fn load(dir: &Path) -> Self {
        Self { records: Kept::load(dir.join("records.json")), history: Kept::load(dir.join("history.json")), resume: Kept::load(dir.join("queue.json")) }
    }

    pub(super) fn played(&self, track: &Track) {
        let track = Plain::from(track.clone());
        self.history.change(|list| {
            list.retain(|t| t.id != track.id);
            list.insert(0, track);
            list.truncate(HISTORY);
        });
    }
}

fn card(t: Tile) -> Card {
    let picture = Track { artwork: t.artwork, ..(&Plain::default()).into() };
    Card { title: t.title, subtitle: t.subtitle, thumbs: Plain::from(picture).thumbs, target: t.target.into(), round: t.round, links: vec![], album: None }
}

#[uniffi::export]
impl SpinCore {
    /// The records in the listener's collection, newest first.
    pub fn collection(&self) -> Vec<Tile> {
        tiles(&self.shared.keep.records.list.lock().unwrap())
    }

    pub fn in_collection(&self, target: TileTarget) -> bool {
        let target = Target::from(target);
        self.shared.keep.records.list.lock().unwrap().iter().any(|c| c.target == target)
    }

    /// Puts a record in the collection, or takes it out. True when it's in now.
    pub fn toggle_collection(&self, record: Tile) -> bool {
        let record = card(record);
        let mut kept = false;
        self.shared.keep.records.change(|list| {
            let before = list.len();
            list.retain(|c| c.target != record.target);
            kept = list.len() == before;
            if kept {
                list.insert(0, record);
            }
        });
        kept
    }

    /// What was played on this phone, newest first.
    pub fn local_history(&self) -> Vec<Track> {
        tracks(&self.shared.keep.history.list.lock().unwrap())
    }

    pub fn clear_local_history(&self) {
        self.shared.keep.history.change(Vec::clear);
    }

    /// Keeps the queue for the next start; an empty one forgets it. For when the queue
    /// changes, and when playback pauses or the app leaves the screen.
    pub fn save_queue(&self, queue: SavedQueue) {
        let resume = Resume { songs: queue.songs.into_iter().map(plain).collect(), index: queue.index, position: queue.position };
        self.shared.keep.resume.change(|list| {
            list.clear();
            if !resume.songs.is_empty() {
                list.push(resume);
            }
        });
    }

    pub fn saved_queue(&self) -> Option<SavedQueue> {
        let list = self.shared.keep.resume.list.lock().unwrap();
        list.first().filter(|r| (r.index as usize) < r.songs.len()).map(|r| SavedQueue { songs: tracks(&r.songs), index: r.index, position: r.position })
    }
}

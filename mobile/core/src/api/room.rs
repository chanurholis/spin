//! Listen together: a room on the relay the desktop app uses, with the same messages, so
//! phones and computers can share one.

use std::sync::{Mutex, Weak};
use std::time::{Duration, Instant};

use super::*;
use crate::jam::{Cmd, Event, GuestCap, Jam, QueueEntry, RoomState, Tick};

/// The part of the host's queue a room sees around the song playing.
const BEFORE: usize = 20;
const AFTER: usize = 100;
/// How often the host says where the song is while nothing else changes.
const TICK_EVERY: Duration = Duration::from_secs(15);

/// A song in the room's queue, and who added it when a guest did.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RoomRow {
    pub track: Track,
    /// Tells two rows of one song apart.
    pub entry: Option<String>,
    pub owner: Option<String>,
    pub added_by: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RoomMember {
    pub id: String,
    pub name: String,
}

/// What the host plays, as a guest follows it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RoomPlayback {
    /// The song's id, empty when nothing is on.
    pub song: String,
    /// Where it is now.
    pub position_ms: u64,
    pub playing: bool,
}

/// What a guest asks of the host.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RoomAsk {
    Add { track: Track },
    PlayNext { track: Track },
    PlayNow { track: Track },
    Toggle,
    Skip,
    Previous,
    Seek { position_ms: u64 },
    /// A row of the queue as the host last sent it.
    Jump { row: u32 },
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RoomEvent {
    /// In the room: the first time, and after a lost connection.
    Joined { you: String, host: String, members: Vec<RoomMember>, guests_control: bool, guests_add: bool },
    Members { host: String, members: Vec<RoomMember> },
    Allowed { guests_control: bool, guests_add: bool },
    /// For a guest: the host's queue, and what plays.
    Queue { rows: Vec<RoomRow>, index: u32, playback: RoomPlayback, play_now: bool },
    Playback { playback: RoomPlayback },
    /// For the host. `row` of a jump is one of the host's own queue.
    Asked { by: RoomMember, ask: RoomAsk, row: RoomRow },
    Notice { text: String },
    Reconnecting,
    /// Over: with why, unless this side left.
    Closed { reason: String },
}

/// Told from the core's threads.
#[uniffi::export(with_foreign)]
pub trait RoomListener: Send + Sync {
    fn happened(&self, event: RoomEvent);
}

#[derive(Clone, PartialEq)]
struct Sent {
    rows: Vec<RoomRow>,
    index: usize,
    song: String,
    playing: bool,
    cap: Option<u32>,
    play_now: bool,
}

#[derive(Default)]
struct Hosting {
    cap: GuestCap,
    play_now: bool,
    /// The queue as last sent, which of the host's rows each of its rows is, and when
    /// what played was where.
    sent: Option<Sent>,
    shown: Vec<u32>,
    tick: Option<(Tick, Instant)>,
}

#[derive(uniffi::Object)]
pub struct Room {
    jam: Jam,
    hosting: Mutex<Hosting>,
}

fn row(track: &model::Track, entry: Option<QueueEntry>) -> RoomRow {
    let (entry, owner, added_by) = entry.map_or((None, None, None), |e| (Some(e.id), Some(e.owner), e.by));
    RoomRow { track: track.into(), entry, owner, added_by }
}

fn entry(r: &RoomRow) -> Option<QueueEntry> {
    Some(QueueEntry { id: r.entry.clone()?, owner: r.owner.clone()?, by: r.added_by.clone() })
}

fn now(t: &Tick, at: Instant) -> RoomPlayback {
    RoomPlayback { song: t.vid.clone(), position_ms: t.position_at(at).as_millis() as u64, playing: t.playing }
}

fn members(list: Vec<crate::jam::Member>) -> Vec<RoomMember> {
    list.into_iter().map(|m| RoomMember { id: m.id, name: m.name }).collect()
}

fn state(s: &Sent, pos: u64) -> RoomState {
    // Older apps read who added what by song, newer ones by row.
    let by = s.rows.iter().filter_map(|r| Some((r.track.id.clone(), r.added_by.clone()?))).collect();
    let owner = s.rows.iter().filter_map(|r| Some((r.track.id.clone(), r.owner.clone()?))).collect();
    let entries = if s.rows.iter().any(|r| r.entry.is_some()) { s.rows.iter().map(entry).collect() } else { Vec::new() };
    RoomState {
        queue: s.rows.iter().map(|r| r.track.clone().into()).collect(),
        index: s.index,
        by,
        owner,
        entries,
        vid: s.song.clone(),
        pos,
        playing: s.playing,
        play_now: s.play_now,
        guest_waiting: s.cap.map_or(GuestCap::UNLIMITED, GuestCap::songs),
    }
}

impl Room {
    fn event(&self, e: Event) -> Option<RoomEvent> {
        Some(match e {
            Event::Welcome { you, host, control, queue, members: list } => RoomEvent::Joined { you, host, members: members(list), guests_control: control, guests_add: queue },
            Event::Members { host, members: list } => RoomEvent::Members { host, members: members(list) },
            Event::Control { on, queue } => RoomEvent::Allowed { guests_control: on, guests_add: queue },
            Event::State(s, at) => {
                let playback = now(&Tick { vid: s.vid.clone(), pos: s.pos, playing: s.playing }, at);
                let by_row = s.entries.len() == s.queue.len();
                let rows = s.queue.iter().enumerate().map(|(i, t)| {
                    let old = || Some(QueueEntry::new(s.owner.get(&t.id).cloned().unwrap_or_default(), Some(s.by.get(&t.id)?.clone())));
                    row(t, if by_row { s.entries[i].clone() } else { old() })
                });
                RoomEvent::Queue { index: s.index.min(s.queue.len().saturating_sub(1)) as u32, playback, play_now: s.play_now, rows: rows.collect() }
            }
            Event::Tick(t, at) => RoomEvent::Playback { playback: now(&t, at) },
            Event::Req { from, name, cmd } => return self.asked(from, name, cmd),
            Event::Notice(text) => RoomEvent::Notice { text },
            Event::Reconnecting => RoomEvent::Reconnecting,
            Event::Closed(reason) => RoomEvent::Closed { reason },
        })
    }

    /// A guest's request, unless they have as many songs waiting as the host lets them.
    fn asked(&self, from: String, name: String, cmd: Cmd) -> Option<RoomEvent> {
        let h = self.hosting.lock().unwrap();
        let (track, ask): (_, fn(Track) -> RoomAsk) = match cmd {
            Cmd::Add { track } => (track, |track| RoomAsk::Add { track }),
            Cmd::Next { track, now: true } if h.play_now => (track, |track| RoomAsk::PlayNow { track }),
            Cmd::Next { track, .. } => (track, |track| RoomAsk::PlayNext { track }),
            cmd => {
                let ask = match cmd {
                    Cmd::Toggle => RoomAsk::Toggle,
                    Cmd::Skip => RoomAsk::Skip,
                    Cmd::Prev => RoomAsk::Previous,
                    Cmd::Seek { pos } => RoomAsk::Seek { position_ms: pos },
                    Cmd::Jump { index } => RoomAsk::Jump { row: *h.shown.get(index)? },
                    Cmd::Add { .. } | Cmd::Next { .. } => unreachable!("matched above"),
                };
                return Some(RoomEvent::Asked { by: RoomMember { id: from, name }, ask, row: row(&model::Track::default(), None) });
            }
        };
        let waiting = h.sent.as_ref().map_or(0, |s| s.rows.iter().skip(s.index + 1).filter(|r| r.owner.as_deref() == Some(&from)).count());
        let ask = ask((&track).into());
        if !matches!(ask, RoomAsk::PlayNow { .. }) && h.cap.limit().is_some_and(|cap| waiting >= cap as usize) {
            log::info!("jam: {name} has {waiting} songs waiting already");
            return None;
        }
        let row = row(&track, Some(QueueEntry::new(from.clone(), Some(name.clone()))));
        Some(RoomEvent::Asked { by: RoomMember { id: from, name }, ask, row })
    }
}

/// A new room's code.
#[uniffi::export]
pub fn new_room_code() -> String {
    crate::jam::new_code()
}

/// The code in what was typed, when it's one.
#[uniffi::export]
pub fn room_code(typed: String) -> Option<String> {
    crate::jam::normalize_code(&typed)
}

/// The link to invite with.
#[uniffi::export]
pub fn room_link(code: String) -> String {
    crate::jam::share_link(&code)
}

#[uniffi::export]
impl Room {
    /// Opens a room (`create`) or joins one. It's left when this is let go of.
    #[uniffi::constructor]
    pub fn new(code: String, create: bool, name: String, listener: Arc<dyn RoomListener>) -> Arc<Self> {
        let wake = Arc::new(tokio::sync::Notify::new());
        let backend = crate::backend::Backend::new(RUNTIME.handle().clone(), {
            let wake = wake.clone();
            move || wake.notify_one()
        });
        let room = Arc::new(Self { jam: Jam::start(&backend, code, create, name), hosting: Default::default() });
        let weak: Weak<Self> = Arc::downgrade(&room);
        RUNTIME.spawn(async move {
            loop {
                wake.notified().await;
                while let Some(e) = {
                    let Some(room) = weak.upgrade() else { return };
                    room.jam.try_recv().map(|e| room.event(e))
                } {
                    let Some(e) = e else { continue };
                    let over = matches!(e, RoomEvent::Closed { .. });
                    listener.happened(e);
                    if over {
                        return;
                    }
                }
            }
        });
        room
    }

    pub fn code(&self) -> String {
        self.jam.code.clone()
    }

    /// Host: what guests may do. `waiting`: how many songs each may have waiting, or none
    /// for as many as they like.
    pub fn allow(&self, control: bool, add: bool, play_now: bool, waiting: Option<u32>) {
        self.jam.set_control(control, add);
        let mut h = self.hosting.lock().unwrap();
        h.cap = waiting.map_or(GuestCap::UNLIMITED, GuestCap::songs);
        h.play_now = play_now;
    }

    /// Host: the queue and what plays, on every change and about once a second. It's sent
    /// only when guests would notice. Songs from Bandcamp can't be shared: a room with one
    /// playing hears nothing till the next.
    pub fn publish(&self, rows: Vec<RoomRow>, index: u32, position_ms: u64, playing: bool) {
        let index = index as usize;
        let mut h = self.hosting.lock().unwrap();
        let from = index.saturating_sub(BEFORE).min(rows.len());
        let to = (index + AFTER).clamp(from, rows.len());
        let shared = |i: usize| rows.get(i).filter(|r| crate::jam::is_video_id(&r.track.id));
        let song = shared(index).map(|r| r.track.id.clone()).unwrap_or_default();
        let shown: Vec<usize> = (from..to).filter(|&i| shared(i).is_some()).collect();
        let before = shown.iter().filter(|&&i| i < index).count();
        let state_now = Sent { rows: shown.iter().map(|&i| rows[i].clone()).collect(), index: before, playing: playing && !song.is_empty(), song, cap: h.cap.limit(), play_now: h.play_now };
        let tick = Tick { vid: state_now.song.clone(), pos: position_ms, playing: state_now.playing };
        if h.sent.as_ref() != Some(&state_now) {
            self.jam.send_state(&state(&state_now, position_ms));
            h.sent = Some(state_now);
            h.shown = shown.into_iter().map(|i| i as u32).collect();
            h.tick = Some((tick, Instant::now()));
            return;
        }
        let Some((last, at)) = &h.tick else { return };
        // Sought: it isn't where it would have played to.
        let jumped = (last.position_at(*at).as_millis() as i64 - position_ms as i64).abs() > 1500;
        if jumped || (tick.playing && at.elapsed() >= TICK_EVERY) {
            self.jam.send_tick(&tick);
            h.tick = Some((tick, Instant::now()));
        }
    }

    /// Guest: asks the host.
    pub fn ask(&self, ask: RoomAsk) {
        self.jam.request(match ask {
            RoomAsk::Add { track } => Cmd::Add { track: track.into() },
            RoomAsk::PlayNext { track } => Cmd::Next { track: track.into(), now: false },
            RoomAsk::PlayNow { track } => Cmd::Next { track: track.into(), now: true },
            RoomAsk::Toggle => Cmd::Toggle,
            RoomAsk::Skip => Cmd::Skip,
            RoomAsk::Previous => Cmd::Prev,
            RoomAsk::Seek { position_ms } => Cmd::Seek { pos: position_ms },
            RoomAsk::Jump { row } => Cmd::Jump { index: row as usize },
        });
    }

    /// Leaves; the host's leaving ends the room for everyone (`end`), or leaves it to them.
    pub fn leave(&self, end: bool) {
        if end {
            self.jam.end();
        }
        self.jam.leave();
    }
}

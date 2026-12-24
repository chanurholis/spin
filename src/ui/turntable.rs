//! The turntable page: albums, singles and EPs played as records. They're picked from the
//! rack beside the deck, where they stand in bins by genre as in a record store (clicked,
//! or dragged onto the platter): a single or an EP is a 7" at 45 RPM, an album a 12" LP
//! at 33⅓. Start turns the platter, and the music plays once the stylus is on the record
//! too (the tonearm dragged onto it, or the cue lever lowered): lifting the arm or stopping
//! the platter pauses it. Where the stylus is set down is where the record plays from, its
//! songs lying across it from edge to run-out. The pitch fader and the wrong speed for a
//! record change the speed, the pitch going along, as on a turntable.

use std::f32::consts::{PI, TAU};

use egui::{Align2, Color32, CornerRadius, Mesh, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

use super::{Action, App};
use crate::backend::Req;
use crate::model::{Card, Target, Thumb};
use crate::sources::bandcamp::{GENRES, List};
use crate::theme;

/// The pitch fader's reach, either way, as a turntable's is.
const PITCH: f32 = 0.08;
/// How long the platter takes to come up to speed or stop, about (s).
const SPIN_UP: f32 = 0.7;
const RPM_33: f32 = 100.0 / 3.0;
const RPM_45: f32 = 45.0;
/// The deck's width to its depth, as a direct-drive deck's plinth.
const ASPECT: f32 = 1.28;
/// The smooth rim of a record outside its first groove (points).
const RIM: f32 = 3.0;
/// How far off the first groove the stylus may be set down and still be at its start:
/// inward, as on a record's lead-in, and outward past the edge (points).
const LEAD_IN: f32 = 3.0;
const PAST_EDGE: f32 = 12.0;
/// How near (s) the music is to where the stylus was set down to be there, and how long a
/// seek to it may take before the arm shows where the music is all the same: a long song's
/// waits on its download.
const CUE_NEAR: f32 = 1.0;
const CUE_WAIT: f64 = 30.0;
/// How long the crate may take before it's asked for again (s).
const STALE: f64 = 30.0;

const RED: Color32 = Color32::from_rgb(0xD7, 0x26, 0x3D);
const VINYL: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0d);
const MAT: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1e);

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Record {
    title: String,
    subtitle: String,
    thumbs: Vec<Thumb>,
    target: Target,
    /// A single or an EP: a 7" at 45 RPM, not a 12" LP at 33⅓.
    seven: bool,
}

impl Record {
    /// An album, single or EP, not a song, a playlist or an artist. Its kind is the first
    /// thing its card says ("Single • …", or Bandcamp's "7″ • …"); one that names none is an LP.
    fn of(c: &Card) -> Option<Record> {
        let Target::Album(_) = c.target else { return None };
        let kind = c.subtitle.split(" • ").next().unwrap_or_default().trim().to_lowercase();
        let seven = matches!(kind.as_str(), "single" | "ep") || kind == crate::sources::bandcamp::SEVEN;
        Some(Record { title: c.title.clone(), subtitle: c.subtitle.clone(), thumbs: c.thumbs.clone(), target: c.target.clone(), seven })
    }

    /// Its size, as its sleeve and the deck say it.
    fn size(&self) -> &'static str {
        if self.seven { "7″" } else { "12″" }
    }

    fn rpm(&self) -> f32 {
        if self.seven { RPM_45 } else { RPM_33 }
    }

    /// Its outer edge, the end of its grooves and its label, for a platter `big` across.
    fn radii(&self, big: f32) -> (f32, f32, f32) {
        if self.seven { (big * 0.56, big * 0.36, big * 0.25) } else { (big * 0.94, big * 0.38, big * 0.31) }
    }
}

#[derive(Default)]
pub struct Deck {
    record: Option<Record>,
    /// The platter's motor is on (Start).
    motor: bool,
    /// The stylus is on the record.
    down: bool,
    /// Set to 45 RPM, not 33⅓.
    rpm45: bool,
    /// The pitch fader, -`PITCH` to `PITCH`.
    pitch: f32,
    /// The music was meant to play last frame: what changes it is what starts or pauses it.
    sounding: bool,
    /// The record's turn (radians) and the platter's speed now (turns a second).
    turn: f32,
    spin: f32,
    /// The strobe dots' turn as the lamp shows them: still at the speed set, drifting off it.
    strobe: f32,
    /// The arm's angle as drawn, and while it's held, the angle under the pointer.
    arm: Option<f32>,
    held: Option<f32>,
    /// How far (radians) the head was from the pointer that took hold of it, kept while it's
    /// held so that the stylus goes where it's aimed.
    grip: f32,
    /// Where the stylus was set down, 0 the record's first groove to 1 its run-out, till the
    /// music is there.
    cue: Option<f32>,
    /// When the music was sent there, while it's on its way.
    sought: Option<f64>,
    /// YouTube Music's genres with their records, as `Req::Crate` brought them, and when
    /// they were asked for while that's on its way.
    bins: Option<Vec<(String, Vec<Record>)>>,
    asked: Option<f64>,
    /// The rack's search box, and the search last made with what it found (on YouTube
    /// Music's side, `None` while it's on its way).
    query: String,
    search: Option<(String, Option<Vec<Record>>)>,
    /// The listener's own records, kept between runs, newest first.
    collection: Vec<Record>,
}

impl Deck {
    /// A deck with the collection kept as `saved` (`collection_json`'s).
    pub fn with_collection(saved: Option<&str>) -> Deck {
        Deck { collection: saved.and_then(|j| serde_json::from_str(j).ok()).unwrap_or_default(), ..Default::default() }
    }

    /// The collection, to keep.
    pub fn collection_json(&self) -> String {
        serde_json::to_string(&self.collection).unwrap_or_default()
    }

    fn kept(&self, r: &Record) -> bool {
        self.collection.iter().any(|k| k.target == r.target)
    }

    /// Into the collection, or out of it if it's there.
    fn keep(&mut self, r: &Record) {
        if self.kept(r) {
            self.collection.retain(|k| k.target != r.target);
        } else {
            self.collection.insert(0, r.clone());
        }
    }

    /// `Resp::Crate`: the genres, each with its albums.
    pub fn arrived(&mut self, bins: Vec<(String, Vec<Card>)>) {
        self.asked = None;
        let bins = bins.into_iter().map(|(genre, cards)| (genre, cards.iter().filter_map(Record::of).collect::<Vec<_>>()));
        self.bins = Some(bins.filter(|(_, records)| !records.is_empty()).collect());
    }

    /// `Resp::CrateFound`: what a search found, if it's still the one asked.
    pub fn found(&mut self, query: &str, cards: &[Card]) {
        if let Some((asked, found)) = &mut self.search
            && asked == query
        {
            *found = Some(cards.iter().filter_map(Record::of).collect());
        }
    }
}

/// The page: the deck, and beside it (under it, in a narrow window) the rack.
pub(super) fn page(app: &mut App, ui: &mut Ui, now: f64) {
    let mut deck = std::mem::take(&mut app.deck);
    super::pages::page_title(ui, crate::tr!("turntable"));
    ui.add_space(14.0);
    let room = ui.available_width();
    let side = room >= 860.0;
    let w = if side { (room * 0.56).min(640.0) } else { room.min(640.0) };
    if side {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(w);
                deck_column(app, &mut deck, ui, w);
            });
            ui.add_space(28.0);
            ui.vertical(|ui| rack(app, &mut deck, ui, now, w / ASPECT + 40.0));
        });
    } else {
        deck_column(app, &mut deck, ui, w);
        ui.add_space(22.0);
        rack(app, &mut deck, ui, now, 420.0);
    }
    sync(app, &mut deck, now);
    app.deck = deck;
}

fn deck_column(app: &mut App, deck: &mut Deck, ui: &mut Ui, w: f32) {
    let (plinth, _) = ui.allocate_exact_size(vec2(w, w / ASPECT), Sense::hover());
    let songs = match &deck.record {
        Some(r) if loaded(app, r) => Songs { lengths: lengths(app), titles: app.queue.entries.iter().map(|e| e.track.title.clone()).collect(), at: progress(app, r) },
        _ => Songs::default(),
    };
    deck_ui(deck, ui, plinth, &songs);
    ui.add_space(12.0);
    status(app, deck, ui);
}

/// The songs of the record on the deck, while it's what the app is playing: their lengths
/// and titles, and how far through the record the music is (0 its edge, 1 its run-out).
#[derive(Default)]
struct Songs {
    lengths: Vec<f32>,
    titles: Vec<String>,
    at: f32,
}

/// Whether the record on the platter is what the app has playing (or paused).
fn loaded(app: &App, r: &Record) -> bool {
    app.queue_source.as_ref() == Some(&r.target)
}

/// The record's songs' lengths, which share its grooves out between them: those of the
/// queue it's playing as, one that has none taking the others' mean.
fn lengths(app: &App) -> Vec<f32> {
    let known: Vec<f32> = app.queue.entries.iter().filter_map(|e| e.track.duration).map(|d| d as f32).collect();
    let mean = if known.is_empty() { 1.0 } else { known.iter().sum::<f32>() / known.len() as f32 };
    app.queue.entries.iter().map(|e| e.track.duration.map_or(mean, |d| (d as f32).max(1.0))).collect()
}

/// The song at `f` across songs of `lengths` (0 the first's start, 1 the last's end), and
/// how far into it that is, 0 to 1.
fn locate(lengths: &[f32], f: f32) -> (usize, f32) {
    let total: f32 = lengths.iter().sum();
    let mut at = f.clamp(0.0, 1.0) * total;
    for (i, &len) in lengths.iter().enumerate() {
        if at < len || i + 1 == lengths.len() {
            return (i, (at / len).clamp(0.0, 1.0));
        }
        at -= len;
    }
    (0, 0.0)
}

/// Where `within` through song `i` of `lengths` is, across them all: `locate`'s inverse.
fn place_of(lengths: &[f32], i: usize, within: f32) -> f32 {
    let total: f32 = lengths.iter().sum();
    if total <= 0.0 || i >= lengths.len() {
        return 0.0;
    }
    (lengths[..i].iter().sum::<f32>() + within.clamp(0.0, 1.0) * lengths[i]) / total
}

/// How far through the record the music is, 0 at its edge to 1 at its run-out.
fn progress(app: &App, r: &Record) -> f32 {
    let Some(i) = app.queue.index.filter(|_| loaded(app, r)) else { return 0.0 };
    let s = &app.audio.status;
    let song = s.duration().map_or(0.0, |d| (s.position_smooth().as_secs_f32() / d.as_secs_f32().max(1.0)).clamp(0.0, 1.0));
    place_of(&lengths(app), i, song)
}

/// The deck's state to the music: starting the record, pausing, resuming, where the
/// stylus was set down, and its speed.
fn sync(app: &mut App, deck: &mut Deck, now: f64) {
    let sounding = deck.motor && deck.down && deck.held.is_none() && deck.record.is_some();
    if sounding != deck.sounding {
        deck.sounding = sounding;
        match &deck.record {
            Some(r) if sounding && !loaded(app, r) => app.actions.push(Action::PlayCollection(r.target.clone(), false)),
            _ if sounding != app.playing() => app.actions.push(Action::TogglePlay),
            _ => {}
        }
    }
    if sounding && deck.record.as_ref().is_some_and(|r| loaded(app, r)) && !app.queue.entries.is_empty() {
        let status = &app.audio.status;
        let song = status.duration().filter(|_| status.started(app.generation)).map(|d| (status.position_smooth().as_secs_f32(), d.as_secs_f32()));
        let to = follow_cue(deck, &lengths(app), app.queue.index, song, now);
        app.actions.extend(to);
    }
    // While it plays, how it sounds is the deck's: its speed with the pitch going along, as
    // a record's does, nothing transposed. The fader at 0 at the record's own speed is the
    // song as it was cut.
    if sounding {
        let speed = heard(deck);
        app.speed = speed;
        app.transpose = 0;
        app.keep_pitch = false;
        if (speed - 1.0).abs() > 1e-3 {
            app.tempo_on = true;
        }
    }
}

/// What takes the music to where the stylus was set down, if it's still to be taken there:
/// to that song of the record's (their `lengths`), then into it once it plays. `index` is
/// the song that's on, `song` how far it is and its length (s) once it plays.
fn follow_cue(deck: &mut Deck, lengths: &[f32], index: Option<usize>, song: Option<(f32, f32)>, now: f64) -> Option<Action> {
    let (i, within) = locate(lengths, deck.cue?);
    // A song just started, set down at its start, is there already: nothing to seek.
    let there = song.is_some_and(|(at, len)| (at - within * len).abs() < CUE_NEAR);
    if let Some(sought) = deck.sought {
        // The arm stays where it was set down till the music has got there, rather than swing
        // back to where the music was. A song that's ended since isn't gone back to.
        if there || index != Some(i) || now - sought > CUE_WAIT {
            deck.cue = None;
            deck.sought = None;
        }
        return None;
    }
    if index != Some(i) {
        return Some(Action::QueueJump(i));
    }
    let (_, len) = song?;
    if there {
        deck.cue = None;
        return None;
    }
    deck.sought = Some(now);
    Some(Action::Seek(within * len))
}

/// How fast the record on the deck plays to how it was cut: the speed set over its own,
/// and the pitch fader.
fn heard(deck: &Deck) -> f32 {
    let native = deck.record.as_ref().map_or(RPM_33, Record::rpm);
    let set = if deck.rpm45 { RPM_45 } else { RPM_33 };
    (set / native * (1.0 + deck.pitch)).clamp(crate::audio::tempo::MIN_SPEED, crate::audio::tempo::MAX_SPEED)
}

/// Puts `r` on the platter: the arm goes back to its rest first, and the speed to the record's.
fn place(deck: &mut Deck, r: Record) {
    if deck.record.as_ref() == Some(&r) {
        return;
    }
    deck.down = false;
    deck.cue = None;
    deck.sought = None;
    deck.rpm45 = r.seven;
    deck.record = Some(r);
}

/// The tonearm's geometry: its pivot and length, and the angle it rests at, for the
/// platter at `c`, `big` across.
struct Arm {
    pivot: Pos2,
    len: f32,
    rest: f32,
}

impl Arm {
    fn new(c: Pos2, big: f32) -> Arm {
        let pivot = c + vec2(1.3, -0.55) * big;
        Arm { pivot, len: (pivot - c).length() * 0.95, rest: PI / 2.0 }
    }

    /// The angle that puts the stylus `r` from the middle of the platter at `c`.
    fn at(&self, c: Pos2, r: f32) -> f32 {
        let to = c - self.pivot;
        let d = to.length();
        let cos = ((d * d + self.len * self.len - r * r) / (2.0 * d * self.len)).clamp(-1.0, 1.0);
        to.angle() - cos.acos()
    }

    fn tip(&self, angle: f32) -> Pos2 {
        self.pivot + Vec2::angled(angle) * self.len
    }
}

/// A ring's piece from `a0` to `a1`, `r0` to `r1` from `c`, its inner edge turned on by
/// `skew`, each corner colored by `color(t, outer)` (`t` 0 to 1 across it). Not smoothed
/// at its edges: what's drawn with it fades out there, or is small.
fn sector(c: Pos2, (r0, r1): (f32, f32), (a0, a1): (f32, f32), skew: f32, color: impl Fn(f32, bool) -> Color32) -> Mesh {
    let steps = (((a1 - a0).abs() * r1 / 6.0).ceil() as u32).clamp(4, 64);
    let mut m = Mesh::default();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = a0 + (a1 - a0) * t;
        m.colored_vertex(c + Vec2::angled(a + skew) * r0, color(t, false));
        m.colored_vertex(c + Vec2::angled(a) * r1, color(t, true));
        if i > 0 {
            let k = 2 * i;
            m.add_triangle(k - 2, k - 1, k);
            m.add_triangle(k - 1, k + 1, k);
        }
    }
    m
}

/// A light's reflection across a disc, still while the disc turns under it: strongest
/// in its middle, gone at its sides.
fn sheen(p: &egui::Painter, c: Pos2, radii: (f32, f32), at: f32, half: f32, peak: f32) {
    p.add(sector(c, radii, (at - half, at + half), 0.0, |t, outer| {
        let bell = (PI * t).sin().powi(2);
        Color32::from_white_alpha((peak * bell * if outer { 1.0 } else { 0.4 }) as u8)
    }));
}

/// A rounded box shaded from `top` to `bottom`.
fn shaded_box(p: &egui::Painter, r: Rect, radius: f32, top: Color32, bottom: Color32) {
    let color = |y: f32| top.lerp_to_gamma(bottom, ((y - r.top()) / r.height()).clamp(0.0, 1.0));
    let mut m = Mesh::default();
    m.colored_vertex(r.center(), color(r.center().y));
    let corners = [(r.right_bottom() + vec2(-radius, -radius), 0.0), (r.left_bottom() + vec2(radius, -radius), PI / 2.0), (r.left_top() + vec2(radius, radius), PI), (r.right_top() + vec2(-radius, radius), PI * 1.5)];
    for (corner, a0) in corners {
        for s in 0..=8 {
            let at = corner + Vec2::angled(a0 + PI / 2.0 * s as f32 / 8.0) * radius;
            m.colored_vertex(at, color(at.y));
        }
    }
    let n = m.vertices.len() as u32 - 1;
    for i in 1..=n {
        m.add_triangle(0, i, if i == n { 1 } else { i + 1 });
    }
    p.add(m);
    // Its edge, smoothed, and lit along the top.
    p.rect_stroke(r, radius, Stroke::new(1.0, Color32::from_white_alpha(14)), egui::StrokeKind::Inside);
}

fn deck_ui(deck: &mut Deck, ui: &mut Ui, plinth: Rect, songs: &Songs) {
    let p = ui.painter().clone();
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let h = plinth.height();

    // The plinth, standing on its feet, the maker's name in its corner.
    for (grow, alpha) in [(6.0, 22), (2.0, 60)] {
        p.rect_filled(plinth.translate(vec2(0.0, grow)).expand(grow * 0.5), 18.0, Color32::from_black_alpha(alpha));
    }
    shaded_box(&p, plinth, 16.0, Color32::from_rgb(0x27, 0x27, 0x2d), Color32::from_rgb(0x16, 0x16, 0x1a));
    let mark = super::shell::wordmark_texture(ui.ctx());
    let mark_h = (h * 0.04).max(12.0);
    let mark_r = Rect::from_min_size(plinth.left_top() + vec2(h * 0.045, h * 0.04), vec2(mark_h * mark.aspect_ratio(), mark_h));
    p.image(mark.id(), mark_r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::from_gray(150));

    // The platter: its rim, with the strobe's dots, and its mat.
    let big = h * 0.42;
    let c = pos2(plinth.left() + h * 0.47, plinth.top() + h * 0.455);
    let platter = Rect::from_center_size(c, Vec2::splat(2.0 * big));
    p.circle_filled(c + vec2(0.0, 3.0), big + 2.0, Color32::from_black_alpha(120));
    p.circle_filled(c, big, Color32::from_gray(0x8c));
    for (at, peak) in [(-2.3, 150.0), (0.85, 110.0)] {
        sheen(&p, c, (big * 0.95, big), at, 0.9, peak);
    }
    let set = if deck.rpm45 { RPM_45 } else { RPM_33 };
    let goal = if deck.motor { set * (1.0 + deck.pitch) / 60.0 } else { 0.0 };
    deck.spin += (goal - deck.spin) * (1.0 - (-dt / (SPIN_UP / 3.0)).exp());
    deck.turn = (deck.turn + deck.spin * TAU * dt) % TAU;
    // The lamp flashes with the mains: what turns at the set speed looks still under it.
    let lamp = if deck.motor { set / 60.0 } else { 0.0 };
    deck.strobe = (deck.strobe + (deck.spin - lamp) * TAU * dt) % TAU;
    if deck.spin > 1e-3 || goal > 0.0 {
        ui.ctx().request_repaint();
    }
    let lit = if deck.motor { Color32::from_rgb(0xff, 0x5a, 0x4a) } else { Color32::from_gray(0x50) };
    for i in 0..96 {
        let a = deck.strobe + i as f32 / 96.0 * TAU;
        p.circle_filled(c + Vec2::angled(a) * big * 0.975, 1.2, if i % 2 == 0 { lit } else { Color32::from_gray(0x5c) });
    }
    p.circle_filled(c, big * 0.95, MAT);
    for k in 1..8 {
        p.circle_stroke(c, big * 0.95 * k as f32 / 8.0, Stroke::new(1.0, Color32::from_white_alpha(5)));
    }

    // The record.
    let dropped = ui.interact(platter, ui.scope_id().with("platter"), Sense::click()).dnd_release_payload::<Record>();
    if let Some(r) = dropped {
        place(deck, (*r).clone());
    }
    let (r_out, r_in, label) = deck.record.as_ref().map_or((big * 0.94, big * 0.38, big * 0.31), |r| r.radii(big));
    let song_marks: Vec<f32> = (1..songs.lengths.len()).map(|i| place_of(&songs.lengths, i, 0.0)).collect();
    match &deck.record {
        Some(r) => record(ui, &p, c, (r_out, r_in, label), r, deck.turn, &song_marks),
        None => {
            // Clear of the spindle.
            p.text(c + vec2(0.0, 12.0), Align2::CENTER_TOP, crate::tr!("turntable-drop-here"), theme::regular(14.0), Color32::from_white_alpha(80));
        }
    }
    // The spindle.
    p.circle_filled(c, 3.6, Color32::from_gray(0xb8));
    p.circle_filled(c + vec2(-1.0, -1.0), 1.3, Color32::from_gray(0xf0));

    tonearm(deck, ui, &p, (c, big), (r_out, r_in), songs, dt);

    // The controls along the front: Start·Stop, then 33 and 45; the pitch fader at the right.
    let bh = (h * 0.075).clamp(26.0, 34.0);
    let y = plinth.bottom() - h * 0.065 - bh / 2.0;
    let x0 = plinth.left() + h * 0.05;
    let start_w = (h * 0.22).max(98.0);
    if button(ui, Rect::from_min_size(pos2(x0, y), vec2(start_w, bh)), crate::tr!("turntable-start-stop"), deck.motor).clicked() {
        deck.motor = !deck.motor;
    }
    for (i, (fast, label)) in [(false, "33"), (true, "45")].into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(x0 + start_w + 10.0 + i as f32 * (bh * 1.4 + 6.0), y), vec2(bh * 1.4, bh));
        if button(ui, r, label, deck.rpm45 == fast).clicked() {
            deck.rpm45 = fast;
        }
    }
    let fader = Rect::from_min_max(pos2(plinth.right() - h * 0.13, plinth.top() + h * 0.46), pos2(plinth.right() - h * 0.04, plinth.bottom() - h * 0.05));
    pitch_fader(ui, deck, fader);
}

/// A record on the platter at `c`: its grooves, the smooth gaps between its songs (at
/// `marks`, 0 its edge to 1 its run-out), the light across it, and its label turning.
fn record(ui: &Ui, p: &egui::Painter, c: Pos2, (r_out, r_in, label): (f32, f32, f32), r: &Record, turn: f32, marks: &[f32]) {
    p.circle_filled(c + vec2(0.0, 1.5), r_out + 1.0, Color32::from_black_alpha(90));
    p.circle_filled(c, r_out, VINYL);
    // The grooves: fine, and not quite even, as cut.
    let groove_out = r_out - RIM;
    let n = ((groove_out - r_in) / 1.3) as u32;
    for g in 0..n {
        let shade = 4 + (g.wrapping_mul(2_654_435_761) >> 29) as u8;
        p.circle_stroke(c, r_in + g as f32 * 1.3, Stroke::new(0.55, Color32::from_white_alpha(shade)));
    }
    for &m in marks {
        let rr = groove_out - (groove_out - r_in) * m;
        p.circle_stroke(c, rr, Stroke::new(2.6, VINYL));
        for edge in [-1.6, 1.6] {
            p.circle_stroke(c, rr + edge, Stroke::new(0.7, Color32::from_white_alpha(22)));
        }
    }
    // The run-out's lock groove, and the rolled edge.
    p.circle_stroke(c, label + (r_in - label) * 0.4, Stroke::new(0.7, Color32::from_white_alpha(14)));
    p.circle_stroke(c, r_out - 0.7, Stroke::new(1.3, Color32::from_white_alpha(24)));
    // A light over the deck, caught in the grooves as two opposite wedges.
    for (at, half, peak) in [(-2.3, 0.42, 34.0), (0.84, 0.42, 34.0), (-0.75, 0.22, 12.0), (2.39, 0.22, 12.0)] {
        sheen(p, c, (label + 2.0, r_out - 1.0), at, half, peak);
    }
    let cover = crate::model::Track { thumbs: r.thumbs.clone(), ..Default::default() };
    let px = (2.0 * label * ui.ctx().pixels_per_point()) as u32;
    if !super::widgets::paint_disc(ui, c, label, &cover, turn, Color32::WHITE, px) {
        p.circle_filled(c, label, RED);
    }
    p.circle_stroke(c, label, Stroke::new(1.0, Color32::from_black_alpha(150)));
    if r.seven {
        // The single's wide hole, filled by an adapter: Spin's own mark.
        let hole = label * 0.48;
        p.circle_filled(c, hole, MAT);
        p.circle_filled(c, hole * 0.96, RED);
        for k in 0..3 {
            let a = turn + k as f32 * TAU / 3.0;
            // The openings' inner ends turned on, as the mark's are, so it reads as turning.
            p.add(sector(c, (hole * 0.4, hole * 0.82), (a, a + 1.25), 0.45, |_, _| MAT));
        }
        p.circle_filled(c, hole * 0.13, MAT);
    }
}

/// The tonearm: dragged by its head, or moved by the cue lever. Set down over the record,
/// the music goes to where it was set down.
fn tonearm(deck: &mut Deck, ui: &mut Ui, p: &egui::Painter, (c, big): (Pos2, f32), (r_out, r_in): (f32, f32), songs: &Songs, dt: f32) {
    let arm = Arm::new(c, big);
    let first = r_out - RIM;
    let goal = match (deck.held, deck.down, &deck.record) {
        (Some(held), ..) => held,
        (None, true, Some(_)) => arm.at(c, first - (first - r_in) * deck.cue.unwrap_or(songs.at)),
        _ => arm.rest,
    };
    // Eased where it goes on its own; in hand it's where the hand is, or it would be let go
    // of somewhere else than where it's seen.
    let angle = deck.arm.filter(|_| deck.held.is_none()).map_or(goal, |a| a + (goal - a) * (1.0 - (-dt / 0.12).exp()));
    if (angle - goal).abs() > 1e-3 {
        ui.ctx().request_repaint();
    }
    deck.arm = Some(angle);
    // Where a stylus at `angle` is on the record, 0 its first groove to 1 its run-out, if it's
    // on it. At its edge, or just past it, that's its first groove: its start.
    let on_record = deck.record.is_some();
    let across = |angle: f32| {
        let r = (arm.tip(angle) - c).length();
        (on_record && r <= r_out + PAST_EDGE).then(|| if r >= first - LEAD_IN { 0.0 } else { ((first - r) / (first - r_in)).clamp(0.0, 1.0) })
    };

    let tip = arm.tip(angle);
    let head = ui.interact(Rect::from_center_size(tip, Vec2::splat(36.0)), ui.scope_id().with("tonearm"), Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
    if (head.dragged() || head.drag_stopped()) && let Some(at) = head.interact_pointer_pos() {
        let inner = deck.record.as_ref().map_or(arm.rest, |_| arm.at(c, r_in));
        let pointer = (at - arm.pivot).angle();
        if head.drag_started() {
            deck.grip = angle - pointer;
        }
        deck.held = Some((pointer + deck.grip).clamp(arm.rest, inner.max(arm.rest)));
    }
    if head.drag_stopped() && let Some(held) = deck.held.take() {
        // Let go over the record: the stylus is on it there; elsewhere it goes back to its rest.
        deck.cue = across(held);
        deck.down = deck.cue.is_some();
        deck.sought = None;
    }

    arm_look(p, &arm, angle, big, deck.held.is_some() || !deck.down);

    // Held over the record: which of its songs it would play from there.
    if let Some(f) = deck.held.and_then(across)
        && !songs.lengths.is_empty()
    {
        let (i, _) = locate(&songs.lengths, f);
        if let Some(title) = songs.titles.get(i) {
            let g = super::widgets::galley(ui, &format!("{}. {title}", i + 1), theme::semibold(12.0), Color32::WHITE, 240.0);
            let at = Rect::from_center_size(tip - vec2(0.0, 34.0), g.size() + vec2(16.0, 8.0));
            p.rect_filled(at, 6.0, Color32::from_black_alpha(200));
            p.galley(at.min + vec2(8.0, 4.0), g, Color32::WHITE);
        }
    }

    // The cue lever, beside the arm's base: back is up, forward down.
    let lever = arm.pivot + vec2(big * 0.33, big * 0.12);
    let resp = ui.interact(Rect::from_center_size(lever, vec2(34.0, 40.0)), ui.scope_id().with("cue"), Sense::click());
    let cue_label = if deck.down { crate::tr!("turntable-lift") } else { crate::tr!("turntable-lower") };
    let resp = super::widgets::named(resp, cue_label).on_hover_text(cue_label).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() && deck.record.is_some() {
        deck.down = !deck.down;
    }
    let t = theme::anim_bool(ui.ctx(), resp.id.with("down"), deck.down, 0.15);
    p.circle_filled(lever, big * 0.05, Color32::from_gray(0x2c));
    let handle = lever + vec2(0.0, -big * 0.09 + big * 0.18 * t);
    p.line_segment([lever, handle], Stroke::new(3.0, Color32::from_gray(0xa0)));
    p.circle_filled(handle, 4.0, if resp.hovered() { Color32::from_gray(0xf0) } else { Color32::from_gray(0xc8) });
}

/// The tonearm at `angle`, for a platter `big` across: its rest, base, counterweight,
/// tube and headshell, and their shadow, falling further while it's `lifted`.
fn arm_look(p: &egui::Painter, arm: &Arm, angle: f32, big: f32, lifted: bool) {
    // The rest the arm sits in, then the arm: its shadow, falling further while it's lifted.
    let tip = arm.tip(angle);
    let rest_at = arm.tip(arm.rest) - Vec2::angled(arm.rest) * big * 0.16;
    p.circle_filled(rest_at, big * 0.035, Color32::from_gray(0x30));
    p.circle_filled(arm.pivot, big * 0.13, Color32::from_gray(0x22));
    p.circle_stroke(arm.pivot, big * 0.13, Stroke::new(1.0, Color32::from_white_alpha(20)));
    let shadow = vec2(1.0, 1.4) * if lifted { 8.0 } else { 2.5 };
    let dir = Vec2::angled(angle);
    // The headshell is set at an angle to the tube, as on a straight arm.
    let shell_dir = Vec2::angled(angle - 0.38);
    let shell_len = big * 0.13;
    let neck = tip - shell_dir * shell_len;
    let back = arm.pivot - dir * big * 0.2;
    let shell = |o: Vec2| {
        let side = vec2(-shell_dir.y, shell_dir.x) * big * 0.034;
        vec![neck + o - side, neck + o + side, tip + o + side + shell_dir * big * 0.02, tip + o - side + shell_dir * big * 0.02]
    };
    p.line_segment([back + shadow, neck + shadow], Stroke::new(6.0, Color32::from_black_alpha(80)));
    p.add(egui::Shape::convex_polygon(shell(shadow), Color32::from_black_alpha(80), Stroke::NONE));
    // The counterweight, the tube with its shine, the headshell with its cartridge and finger lift.
    p.line_segment([arm.pivot - dir * big * 0.12, arm.pivot - dir * big * 0.3], Stroke::new(big * 0.1, Color32::from_gray(0x3a)));
    for k in 0..4 {
        let at = arm.pivot - dir * big * (0.15 + k as f32 * 0.045);
        let across_w = vec2(-dir.y, dir.x) * big * 0.05;
        p.line_segment([at - across_w, at + across_w], Stroke::new(1.0, Color32::from_white_alpha(24)));
    }
    p.line_segment([back, neck], Stroke::new(5.0, Color32::from_gray(0xb4)));
    let shine = vec2(-dir.y, dir.x) * -1.2;
    p.line_segment([back + shine, neck + shine], Stroke::new(1.4, Color32::from_gray(0xee)));
    p.add(egui::Shape::convex_polygon(shell(Vec2::ZERO), Color32::from_gray(0x2a), Stroke::new(1.0, Color32::from_gray(0x4a))));
    let side = vec2(-shell_dir.y, shell_dir.x);
    p.line_segment([tip - side * big * 0.02, tip + side * big * 0.02], Stroke::new(big * 0.045, RED));
    p.line_segment([neck + side * big * 0.03, neck + side * big * 0.09], Stroke::new(2.0, Color32::from_gray(0xb4)));
    // The pivot's gimbal.
    p.circle_filled(arm.pivot, big * 0.07, Color32::from_gray(0x6a));
    p.circle_filled(arm.pivot, big * 0.045, Color32::from_gray(0xb0));
    p.circle_filled(arm.pivot + vec2(-1.5, -1.5), big * 0.015, Color32::from_gray(0xf2));
}

/// A deck's button: lit in red while `on`.
fn button(ui: &mut Ui, r: Rect, label: &str, on: bool) -> egui::Response {
    let resp = super::widgets::named(ui.interact(r, ui.scope_id().with(("deck-button", label)), Sense::click()), label).on_hover_cursor(egui::CursorIcon::PointingHand);
    let h = theme::anim_bool(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
    let press = if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 };
    let p = ui.painter();
    p.rect_filled(r.translate(vec2(0.0, 1.5)), 6.0, Color32::from_black_alpha(120));
    let top = r.translate(vec2(0.0, press));
    shaded_box(p, top, 6.0, Color32::from_gray(0x3c + (14.0 * h) as u8), Color32::from_gray(0x2a + (10.0 * h) as u8));
    if on {
        p.circle_filled(pos2(top.left() + 9.0, top.center().y), 3.0, RED);
        p.circle_filled(pos2(top.left() + 9.0, top.center().y), 6.0, Color32::from_rgba_unmultiplied(0xD7, 0x26, 0x3D, 40));
    }
    p.text(top.center() + vec2(if on { 5.0 } else { 0.0 }, 0.0), Align2::CENTER_CENTER, label, theme::semibold(11.0), Color32::from_gray(0xe0));
    resp
}

/// The pitch fader: up is slower, as on a turntable; a double click puts it back at 0.
fn pitch_fader(ui: &mut Ui, deck: &mut Deck, r: Rect) {
    let p = ui.painter().clone();
    let slot = Rect::from_center_size(r.center() + vec2(4.0, 8.0), vec2(5.0, r.height() - 34.0));
    p.rect_filled(slot.expand(1.0), 3.0, Color32::from_white_alpha(12));
    p.rect_filled(slot, 2.5, Color32::from_black_alpha(200));
    for k in -4..=4 {
        let y = slot.center().y + k as f32 / 4.0 * slot.height() / 2.0;
        p.line_segment([pos2(slot.left() - 13.0, y), pos2(slot.left() - (if k == 0 { 5.0 } else { 8.0 }), y)], Stroke::new(1.0, Color32::from_white_alpha(if k == 0 { 170 } else { 50 })));
    }
    let y_of = |v: f32| slot.center().y + v / PITCH * slot.height() / 2.0;
    let resp = ui.interact(slot.expand2(vec2(16.0, 10.0)), ui.scope_id().with("pitch"), Sense::click_and_drag());
    let resp = super::widgets::named(resp, crate::tr!("turntable-pitch")).on_hover_cursor(egui::CursorIcon::ResizeVertical);
    if resp.double_clicked() {
        deck.pitch = 0.0;
    } else if (resp.dragged() || resp.clicked()) && let Some(at) = resp.interact_pointer_pos() {
        let v = ((at.y - slot.center().y) / (slot.height() / 2.0) * PITCH).clamp(-PITCH, PITCH);
        // Held at 0 near it, as a fader's detent.
        deck.pitch = if v.abs() < PITCH * 0.03 { 0.0 } else { (v * 1000.0).round() / 1000.0 };
    }
    let knob = Rect::from_center_size(pos2(slot.center().x, y_of(deck.pitch)), vec2(28.0, 15.0));
    p.rect_filled(knob.translate(vec2(0.0, 2.0)), 3.0, Color32::from_black_alpha(130));
    shaded_box(&p, knob, 3.0, Color32::from_gray(0xd8), Color32::from_gray(0x9a));
    p.line_segment([knob.left_center() + vec2(3.0, 0.0), knob.right_center() - vec2(3.0, 0.0)], Stroke::new(1.5, RED));
    p.text(pos2(r.center().x, r.top()), Align2::CENTER_TOP, format!("{:+.1}%", deck.pitch * 100.0), theme::semibold(11.0), Color32::from_gray(0xc8));
}

/// What's on the deck and what to do next, beside its sleeve: a click on that shows the
/// cover whole.
fn status(app: &mut App, deck: &mut Deck, ui: &mut Ui) {
    let next = match &deck.record {
        None => crate::tr!("turntable-pick"),
        Some(_) if !deck.motor && !deck.down => crate::tr!("turntable-hint-start"),
        Some(_) if !deck.down => crate::tr!("turntable-hint-arm"),
        Some(_) if !deck.motor => crate::tr!("turntable-hint-motor"),
        Some(_) => "",
    };
    ui.horizontal_top(|ui| {
        if let Some(r) = &deck.record {
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(if r.seven { 72.0 } else { 92.0 }), Sense::click());
            let resp = super::widgets::named(resp, crate::tr!("turntable-cover")).on_hover_text(crate::tr!("turntable-cover")).on_hover_cursor(egui::CursorIcon::ZoomIn);
            let lift = theme::anim_bool(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
            sleeve(ui, ui.painter(), r, rect.translate(vec2(0.0, -3.0 * lift)), 0.0, false);
            if resp.clicked() {
                app.actions.push(Action::PreviewAlbumCover(r.thumbs.clone()));
            }
            ui.add_space(12.0);
        }
        ui.vertical(|ui| {
            if let Some(r) = &deck.record {
                let rpm = if r.seven { "45 RPM" } else { "33⅓ RPM" };
                let speed = heard(deck);
                let size = if (speed - 1.0).abs() > 1e-3 { format!("{} · {rpm} · {speed:.2}×", r.size()) } else { format!("{} · {rpm}", r.size()) };
                ui.label(egui::RichText::new(&r.title).font(theme::semibold(16.0)).color(theme::text()));
                ui.label(egui::RichText::new([r.subtitle.as_str(), size.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ")).color(theme::text_dim()));
            }
            if !next.is_empty() {
                ui.label(egui::RichText::new(next).color(theme::text_dim()));
            }
            if let Some(r) = deck.record.clone() {
                ui.add_space(6.0);
                let kept = deck.kept(&r);
                let label = if kept { crate::tr!("turntable-in-collection") } else { crate::tr!("turntable-add-collection") };
                if super::widgets::pill(ui, label, Some(if kept { theme::icon::CHECK } else { theme::icon::LIST_PLUS }), !kept).clicked() {
                    deck.keep(&r);
                    app.toast(if kept { crate::tr!("turntable-collection-removed") } else { crate::tr!("turntable-collection-added") });
                }
            }
        });
    });
}

/// The collection, in the listener's profile (Settings › Account): their records by where
/// they're from, YouTube Music's and Bandcamp's apart. A click puts one on the deck.
pub(super) fn collection(app: &mut App, ui: &mut Ui) {
    const SIDE: f32 = 96.0;
    let count = app.deck.collection.len().to_string();
    let mut play = None;
    let mut drop = None;
    super::pages::settings_section(ui, crate::tr!("turntable-collection"), Some(&count), None, |ui| {
        if app.deck.collection.is_empty() {
            ui.label(egui::RichText::new(crate::tr!("turntable-collection-empty")).color(theme::text_dim()));
            return;
        }
        let bandcamp = |r: &&Record| matches!(&r.target, Target::Album(id) if crate::sources::bandcamp::is_id(id));
        for (source, from_bandcamp) in [("YouTube Music", false), ("Bandcamp", true)] {
            let records: Vec<&Record> = app.deck.collection.iter().filter(|r| bandcamp(r) == from_bandcamp).collect();
            if records.is_empty() {
                continue;
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new(format!("{source} · {}", records.len())).font(theme::semibold(14.0)).color(theme::text()));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
                for r in records {
                    let (rect, resp) = ui.allocate_exact_size(vec2(SIDE, SIDE + 34.0), Sense::click());
                    let resp = super::widgets::named(resp, &r.title).on_hover_text(format!("{}\n{}", r.title, r.subtitle)).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let lift = theme::anim_bool(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.12);
                    let cover = Rect::from_min_size(rect.min + vec2(0.0, 6.0 - 6.0 * lift), Vec2::splat(SIDE));
                    sleeve(ui, ui.painter(), r, cover, lift * 0.5, false);
                    let mut text = egui::text::LayoutJob::simple(r.title.clone(), theme::regular(12.0), theme::text(), SIDE);
                    text.wrap.max_rows = 2;
                    let galley = ui.fonts_mut(|f| f.layout_job(text));
                    ui.painter().galley(pos2(rect.left(), rect.top() + SIDE + 9.0), galley, theme::text());
                    // Out of the collection, by the button in its corner while it's pointed at.
                    let x = Rect::from_center_size(cover.right_top() + vec2(-11.0, 11.0), Vec2::splat(18.0));
                    let x_resp = ui.interact(x, resp.id.with("drop"), Sense::click());
                    let x_resp = super::widgets::named(x_resp, crate::tr!("turntable-collection-remove")).on_hover_text(crate::tr!("turntable-collection-remove"));
                    if resp.hovered() || x_resp.hovered() {
                        ui.painter().circle_filled(x.center(), 9.0, Color32::from_black_alpha(if x_resp.hovered() { 230 } else { 170 }));
                        ui.painter().text(x.center(), Align2::CENTER_CENTER, theme::icon::X, theme::icon_font(11.0), Color32::WHITE);
                    }
                    if x_resp.clicked() {
                        drop = Some(r.clone());
                    } else if resp.clicked() {
                        play = Some(r.clone());
                    }
                }
            });
        }
    });
    if let Some(r) = drop {
        app.deck.keep(&r);
    }
    if let Some(r) = play {
        place(&mut app.deck, r);
        app.actions.push(Action::Go(super::Page::Turntable));
    }
}

/// The rack: a bin for each genre, its records standing in a row, and above them a bin of
/// what the search box found. On YouTube Music's side the genres are Explore's, with the
/// albums each one's page has; on Bandcamp's, vinyl that sells most now under a few of
/// its genre tags.
fn rack(app: &mut App, deck: &mut Deck, ui: &mut Ui, now: f64, height: f32) {
    // As tall as the box from the start, so the heading is level with it.
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.label(egui::RichText::new(crate::tr!("turntable-crate")).font(theme::semibold(18.0)).color(theme::text()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if deck.search.is_some() && super::widgets::icon_button(ui, theme::icon::X, 14.0, crate::tr!("turntable-search-clear"), false).clicked() {
                deck.search = None;
                deck.query.clear();
            }
            // The icon in its own font: in the text's, its code is another sign.
            let mut hint = egui::text::LayoutJob::default();
            let format = |font| egui::TextFormat { font_id: font, color: theme::text_faint(), valign: egui::Align::Center, ..Default::default() };
            hint.append(&theme::icon::SEARCH.to_string(), 0.0, format(theme::icon_font(14.0)));
            hint.append(crate::tr!("turntable-search"), 8.0, format(theme::regular(14.0)));
            let edit = ui.add(egui::TextEdit::singleline(&mut deck.query).hint_text(hint).desired_width(ui.available_width().min(260.0)));
            let query = deck.query.trim();
            if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !query.is_empty() {
                if !app.bandcamp {
                    app.backend.request(Req::CrateSearch(query.to_owned()));
                }
                deck.search = Some((query.to_owned(), None));
            }
        });
    });
    ui.add_space(8.0);
    // ponytail: Bandcamp's bins are made again each frame from its lists' cards; keep them in `Deck` if that shows.
    let (bins, waiting) = if app.bandcamp {
        let backend = app.backend.clone();
        let bins: Vec<(String, Vec<Record>)> = GENRES
            .iter()
            .map(|(tag, name)| (name().to_owned(), app.bc.cards(&backend, &List::Genre(tag), now).iter().filter_map(Record::of).collect::<Vec<_>>()))
            .filter(|(_, records)| !records.is_empty())
            .collect();
        let waiting = bins.is_empty();
        (bins, waiting)
    } else {
        if deck.bins.is_none() && deck.asked.is_none_or(|t| now - t > STALE) {
            deck.asked = Some(now);
            app.backend.request(Req::Crate);
        }
        // Out of the deck while they're drawn, the deck taking a record from them.
        let waiting = deck.bins.is_none();
        (deck.bins.take().unwrap_or_default(), waiting)
    };
    // What the search found: Bandcamp's from its own list of the search, which has songs
    // and artists too.
    let mut search = deck.search.take();
    if app.bandcamp && let Some((query, found)) = &mut search {
        let backend = app.backend.clone();
        *found = app.bc.listed(&backend, &List::Search(query.clone()), now).map(|cards| cards.iter().filter_map(Record::of).collect());
    }
    if bins.is_empty() && search.is_none() {
        ui.label(egui::RichText::new(if waiting { crate::tr!("ui-loading") } else { crate::tr!("nav-empty") }).color(theme::text_dim()));
    }
    let mut cover = None;
    egui::ScrollArea::vertical().id_salt("turntable-rack").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
        match &search {
            Some((query, Some(found))) if !found.is_empty() => {
                cover = cover.take().or(bin(ui, deck, &format!("“{query}”"), found));
                ui.add_space(10.0);
            }
            Some((_, found)) => {
                ui.label(egui::RichText::new(if found.is_some() { crate::tr!("turntable-search-none") } else { crate::tr!("ui-loading") }).color(theme::text_dim()));
                ui.add_space(10.0);
            }
            None => {}
        }
        for (genre, records) in &bins {
            cover = cover.take().or(bin(ui, deck, genre, records));
            ui.add_space(10.0);
        }
    });
    deck.search = search;
    if !app.bandcamp && !waiting {
        deck.bins = Some(bins);
    }
    if let Some(thumbs) = cover {
        app.actions.push(Action::PreviewAlbumCover(thumbs));
    }
}

/// One bin: its divider standing up at the front with the genre (or search) on its tab,
/// then the LPs in a row, each sleeve a little in front of the one before, then behind
/// a divider of their own the 7″s. A sleeve under the pointer stands up out of the bin,
/// its record drawn half out; the cover asked for with a right click is returned.
fn bin(ui: &mut Ui, deck: &mut Deck, genre: &str, records: &[Record]) -> Option<Vec<Thumb>> {
    const LP: f32 = 108.0;
    const SEVEN: f32 = 78.0;
    /// Room above the sleeves, for the divider's tab and a record drawn out.
    const HEAD: f32 = 40.0;
    /// Under the bin's front: the row's scroll bar.
    const FOOT: f32 = 12.0;
    const LIP: f32 = 24.0;
    /// The divider's tab at its widest, and the room at each side of its name.
    const TAB: f32 = 170.0;
    const TAB_PAD: f32 = 11.0;
    let outer_h = HEAD + LP + FOOT;
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), outer_h), Sense::hover());
    let p = ui.painter().clone();
    let floor = outer.bottom() - FOOT;
    p.rect_filled(Rect::from_min_max(pos2(outer.left(), floor - LP * 0.75), pos2(outer.right(), floor)), CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }, Color32::from_rgb(0x15, 0x15, 0x1a));

    // Laid out from the row's corner: the dividers, and each record's sleeve (LPs first).
    // A long name (a search is as long as it was typed) is cut to its tab.
    let tab = super::widgets::galley(ui, genre, theme::semibold(12.0), Color32::WHITE, TAB - 2.0 * TAB_PAD);
    let tab_w = (tab.size().x + 2.0 * TAB_PAD).clamp(64.0, TAB);
    let small = p.layout_no_wrap("7″".to_owned(), theme::semibold(11.0), Color32::WHITE);
    let small_w = small.size().x + 16.0;
    let local_floor = outer_h - FOOT;
    let order: Vec<usize> = (0..records.len()).filter(|&i| !records[i].seven).chain((0..records.len()).filter(|&i| records[i].seven)).collect();
    let mut covers = vec![Rect::NOTHING; records.len()];
    let mut sevens_divider = None;
    let mut x = tab_w + 4.0;
    for (k, &i) in order.iter().enumerate() {
        if records[i].seven && sevens_divider.is_none() && k > 0 {
            // After the last LP, shown whole.
            x = covers[order[k - 1]].right() + 6.0;
            sevens_divider = Some(Rect::from_min_max(pos2(x, local_floor - SEVEN - 22.0), pos2(x + small_w, local_floor)));
            x += small_w + 4.0;
        }
        let side = if records[i].seven { SEVEN } else { LP };
        covers[i] = Rect::from_min_size(pos2(x, local_floor - side), Vec2::splat(side));
        x += side * 0.4;
    }
    let row_w = order.last().map_or(tab_w, |&i| covers[i].right()) + 8.0;

    let mut cover = None;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(outer.shrink2(vec2(6.0, 0.0))));
    egui::ScrollArea::horizontal().id_salt(("turntable-bin", genre)).auto_shrink([false, true]).show(&mut child, |ui| {
        let (row, _) = ui.allocate_exact_size(vec2(row_w, outer_h), Sense::hover());
        let p = ui.painter().clone();
        let to_row = row.min.to_vec2();
        let covers: Vec<Rect> = covers.iter().map(|r| r.translate(to_row)).collect();
        // The dividers: taller than the records they stand before, their tabs over them.
        let divider = Rect::from_min_max(row.min + vec2(0.0, local_floor - LP - 24.0), row.min + vec2(tab_w, local_floor));
        p.rect_filled(divider, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, RED);
        super::widgets::galley_tipped(ui, divider.min + vec2(TAB_PAD, 5.0), tab, Color32::WHITE, genre);
        if let Some(d) = sevens_divider.map(|d| d.translate(to_row)) {
            p.rect_filled(d, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, Color32::from_rgb(0x3a, 0x3a, 0x44));
            p.galley(d.min + vec2(8.0, 4.0), small, Color32::WHITE);
        }

        // What's seen of each sleeve is what the next leaves showing: that's what the pointer finds.
        let mut hovered = None;
        for (k, &i) in order.iter().enumerate() {
            let r = &records[i];
            let right = order.get(k + 1).map_or(covers[i].right(), |&n| covers[n].left().min(covers[i].right()));
            let shows = Rect::from_min_max(covers[i].min, pos2(right, covers[i].bottom()));
            let resp = ui.interact(shows, ui.scope_id().with(("sleeve", genre, i)), Sense::click_and_drag());
            let tip = format!("{}\n{}\n{}", r.title, r.subtitle, crate::tr!("turntable-cover-hint"));
            let resp = super::widgets::named(resp, &r.title).on_hover_text(tip).on_hover_cursor(egui::CursorIcon::Grab);
            if resp.hovered() || resp.dragged() {
                hovered = Some(i);
            }
            if resp.drag_started() {
                egui::DragAndDrop::set_payload(ui.ctx(), r.clone());
            }
            if resp.dragged() && let Some(at) = ui.ctx().pointer_interact_pos() {
                let side = covers[i].width();
                let layer = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, resp.id.with("ghost")));
                layer.circle_filled(at, side * 0.47, VINYL);
                layer.circle_stroke(at, side * 0.3, Stroke::new(0.6, Color32::from_white_alpha(18)));
                layer.circle_filled(at, side * if r.seven { 0.2 } else { 0.16 }, RED);
            }
            if resp.clicked() {
                place(deck, r.clone());
            }
            if resp.secondary_clicked() {
                cover = Some(r.thumbs.clone());
            }
        }
        let paint_order = order.iter().copied().filter(|&i| Some(i) != hovered).chain(hovered);
        for i in paint_order {
            let lift = theme::anim_bool(ui.ctx(), ui.scope_id().with(("lift", genre, i)), hovered == Some(i), 0.15);
            sleeve(ui, &p, &records[i], covers[i].translate(vec2(0.0, -12.0 * lift)), lift, deck.record.as_ref() == Some(&records[i]));
        }
    });
    // The bin's front, over the sleeves' feet.
    let lip = Rect::from_min_max(pos2(outer.left(), floor - LIP), pos2(outer.right(), floor));
    shaded_box(&p, lip, 4.0, Color32::from_rgb(0x30, 0x30, 0x38), Color32::from_rgb(0x1c, 0x1c, 0x22));
    cover
}

/// A record's sleeve at `cover`, its size in its corner, with its record drawn `out` of it
/// (0 to 1) — unless the record is on the deck (`away`), when the sleeve is marked.
fn sleeve(ui: &Ui, p: &egui::Painter, r: &Record, cover: Rect, out: f32, away: bool) {
    let side = cover.width();
    // Its shadow on the sleeve behind it.
    p.rect_filled(cover.translate(vec2(-4.0, 1.0)), 3.0, Color32::from_black_alpha(70));
    if !away && out > 0.01 {
        // A 7″'s wide hole, an LP's label.
        let c = pos2(cover.center().x, cover.center().y - side * 0.3 * out);
        p.circle_filled(c, side * 0.47, VINYL);
        p.circle_stroke(c, side * 0.36, Stroke::new(0.6, Color32::from_white_alpha(16)));
        p.circle_stroke(c, side * 0.47 - 0.6, Stroke::new(1.0, Color32::from_white_alpha(26)));
        p.circle_filled(c, side * if r.seven { 0.2 } else { 0.16 }, RED);
        if r.seven {
            p.circle_filled(c, side * 0.09, Color32::from_rgb(0x15, 0x15, 0x1a));
        }
    }
    super::widgets::paint_cover(ui, cover, &r.thumbs, 3.0, 1.0);
    p.rect_stroke(cover, 3.0, Stroke::new(1.0, Color32::from_white_alpha(16)), egui::StrokeKind::Inside);
    let badge = p.layout_no_wrap(r.size().to_owned(), theme::semibold(9.5), Color32::WHITE);
    let at = Rect::from_min_size(cover.min + vec2(4.0, 4.0), badge.size() + vec2(8.0, 3.0));
    p.rect_filled(at, 3.0, if r.seven { Color32::from_rgba_unmultiplied(0x2a, 0x2a, 0x33, 220) } else { Color32::from_rgba_unmultiplied(0xD7, 0x26, 0x3D, 225) });
    p.galley(at.min + vec2(4.0, 1.5), badge, Color32::WHITE);
    if away {
        p.rect_filled(Rect::from_min_size(cover.min, vec2(side, 3.0)), CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, RED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stylus_lands_where_it_is_aimed() {
        let (c, big) = (pos2(200.0, 150.0), 120.0);
        let arm = Arm::new(c, big);
        // At rest it's clear of the platter; over the record it's on the groove asked for.
        assert!((arm.tip(arm.rest) - c).length() > big);
        for r in [big * 0.94, big * 0.6, big * 0.36] {
            let a = arm.at(c, r);
            assert!(((arm.tip(a) - c).length() - r).abs() < 0.01, "{r}");
            assert!(a > arm.rest);
        }
        // Inward is further from the rest.
        assert!(arm.at(c, big * 0.4) > arm.at(c, big * 0.9));
    }

    #[test]
    fn albums_are_lps_and_singles_and_eps_are_sevens() {
        let card = |subtitle: &str, target| Card { title: "x".into(), subtitle: subtitle.into(), thumbs: Vec::new(), target, round: false, links: Vec::new(), album: None };
        let lp = Record::of(&card("Album • Someone • 1959", Target::Album("a".into()))).unwrap();
        let single = Record::of(&card("Single • Someone", Target::Album("b".into()))).unwrap();
        let ep = Record::of(&card("EP • Someone", Target::Album("c".into()))).unwrap();
        // Bandcamp's say only who by.
        let bandcamp = Record::of(&card("Someone", Target::Album("bc:d".into()))).unwrap();
        assert!(Record::of(&card("7″ • Someone", Target::Album("bc:e".into()))).unwrap().seven);
        assert_eq!([lp.rpm(), single.rpm(), ep.rpm(), bandcamp.rpm()], [RPM_33, RPM_45, RPM_45, RPM_33]);
        // Songs and playlists aren't records.
        assert!(Record::of(&card("Playlist • YouTube Music", Target::Playlist("e".into()))).is_none());
        assert!(Record::of(&card("Song", Target::Song(Default::default()))).is_none());
        // A record goes on at its own speed, the arm lifted.
        let mut deck = Deck::default();
        place(&mut deck, lp);
        assert!(!deck.rpm45);
        deck.down = true;
        deck.cue = Some(0.5);
        place(&mut deck, single);
        assert!(deck.rpm45 && !deck.down && deck.cue.is_none());
    }

    #[test]
    fn the_collection_is_kept_between_runs() {
        let record = |id: &str| Record { title: id.into(), subtitle: String::new(), thumbs: Vec::new(), target: Target::Album(id.into()), seven: false };
        let mut deck = Deck::with_collection(None);
        deck.keep(&record("a"));
        deck.keep(&record("bc:b"));
        // Newest first; a second keep takes it out.
        let back = Deck::with_collection(Some(&deck.collection_json()));
        assert_eq!(back.collection, [record("bc:b"), record("a")]);
        deck.keep(&record("a"));
        assert!(!deck.kept(&record("a")) && deck.kept(&record("bc:b")));
        assert!(Deck::with_collection(Some("not json")).collection.is_empty());
    }

    /// A bin's name stays inside its tab, however long a search is.
    #[test]
    fn a_long_search_stays_in_its_tab() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx, "Inter", &[]);
        let record = Record { title: String::new(), subtitle: String::new(), thumbs: Vec::new(), target: Target::Album("a".into()), seven: false };
        for name in ["Jazz", "“the complete columbia studio recordings”", "“אלבומים וסינגלים של כל האמנים שאני אוהב”"] {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 300.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| _ = bin(ui, &mut Deck::default(), name, std::slice::from_ref(&record)));
            out.textures_delta.clear();
            let tab = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == RED && r.rect.height() > 100.0 => Some(r.rect),
                _ => None,
            });
            let text = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.pos.x > 0.0 && t.galley.size().x > 20.0 => Some(Rect::from_min_size(t.pos, t.galley.size())),
                _ => None,
            });
            let (tab, text) = (tab.expect("the tab"), text.expect("its name"));
            assert!(tab.contains_rect(text), "{name}: {text:?} in {tab:?}");
        }
    }

    #[test]
    fn the_record_sounds_as_cut_at_its_own_speed() {
        let record = |seven| Record { title: String::new(), subtitle: String::new(), thumbs: Vec::new(), target: Target::Album("a".into()), seven };
        let mut deck = Deck::default();
        place(&mut deck, record(false));
        assert_eq!(heard(&deck), 1.0);
        // An LP at 45 is fast and high; a 7″ at 33 slow and low.
        deck.rpm45 = true;
        assert!((heard(&deck) - 1.35).abs() < 1e-4);
        place(&mut deck, record(true));
        assert_eq!(heard(&deck), 1.0);
        deck.rpm45 = false;
        assert!((heard(&deck) - 0.7407).abs() < 1e-3);
        // The fader moves it by what it says.
        deck.rpm45 = true;
        deck.pitch = -0.05;
        assert!((heard(&deck) - 0.95).abs() < 1e-4);
    }

    #[test]
    fn where_the_stylus_is_set_down_is_a_song_and_a_time_in_it() {
        let lens = [100.0, 300.0, 100.0];
        assert_eq!(locate(&lens, 0.0), (0, 0.0));
        assert_eq!(locate(&lens, 0.5), (1, 0.5));
        assert_eq!(locate(&lens, 1.0), (2, 1.0));
        // The song after a gap starts at it.
        assert_eq!(locate(&lens, 0.2), (1, 0.0));
        for (i, within) in [(0, 0.3), (1, 0.75), (2, 0.1)] {
            let (j, w) = locate(&lens, place_of(&lens, i, within));
            assert_eq!(j, i);
            assert!((w - within).abs() < 1e-4);
        }
        assert_eq!(place_of(&lens, 3, 0.0), 0.0);
    }

    /// The head dragged from its rest and let go over the record is where it's let go, however
    /// it was taken hold of; at the edge or just past it that's the record's start, wherever
    /// the music was.
    #[test]
    fn the_stylus_can_be_set_down_at_the_edge() {
        let plinth = Rect::from_min_size(pos2(20.0, 20.0), vec2(640.0, 500.0));
        let (c, big) = (pos2(20.0 + 235.0, 20.0 + 227.5), 210.0);
        let arm = Arm::new(c, big);
        // Taken hold of off its middle.
        let off = 0.03;
        let at = |angle: f32| arm.pivot + Vec2::angled(angle + off) * arm.len;
        for seven in [false, true] {
            let r = Record { title: String::new(), subtitle: String::new(), thumbs: Vec::new(), target: Target::Album("a".into()), seven };
            let (r_out, r_in, _) = r.radii(big);
            let first = r_out - RIM;
            let drop_at = |radius: f32| {
                let ctx = egui::Context::default();
                crate::theme::install_fonts(&ctx, "Inter", &[]);
                let mut deck = Deck { record: Some(r.clone()), motor: true, ..Default::default() };
                let songs = Songs { lengths: vec![200.0, 300.0], titles: vec!["One".into(), "Two".into()], at: 0.5 };
                let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
                let (from, to) = (at(arm.rest), at(arm.at(c, radius)));
                let frames = [vec![], vec![egui::Event::PointerMoved(from)], vec![button(from, true)], vec![egui::Event::PointerMoved(to)], vec![button(to, false)]];
                for (i, events) in frames.into_iter().chain((0..60).map(|_| vec![])).enumerate() {
                    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(700.0, 560.0))), time: Some(i as f64 / 60.0), events, ..Default::default() };
                    ctx.run_ui(input, |ui| deck_ui(&mut deck, ui, plinth, &songs)).textures_delta.clear();
                }
                (deck.down, deck.cue, (arm.tip(deck.arm.unwrap()) - c).length())
            };
            for radius in [r_out + 8.0, r_out, first, first - 2.0] {
                let (down, cue, rests) = drop_at(radius);
                assert_eq!((down, cue), (true, Some(0.0)), "{radius}");
                assert!((rests - first).abs() < 0.5, "{rests}");
            }
            let (down, cue, rests) = drop_at((first + r_in) / 2.0);
            assert!(down && (cue.unwrap() - 0.5).abs() < 0.01 && (rests - (first + r_in) / 2.0).abs() < 0.5, "{cue:?} {rests}");
            // Well off the record, it goes back to its rest.
            assert!(!drop_at(r_out + 40.0).0);
        }
    }

    /// Set down at the edge with the music further on, it goes back to the record's start,
    /// and the arm waits there for it.
    #[test]
    fn the_music_goes_to_where_the_stylus_is_set_down() {
        let lens = [100.0, 300.0];
        let set_down = |f| Deck { cue: Some(f), ..Default::default() };

        // From the second song: to the first, which starts at its start by itself.
        let mut deck = set_down(0.0);
        assert!(matches!(follow_cue(&mut deck, &lens, Some(1), Some((40.0, 300.0)), 0.0), Some(Action::QueueJump(0))));
        assert!(follow_cue(&mut deck, &lens, Some(0), None, 0.1).is_none() && deck.cue == Some(0.0));
        assert!(follow_cue(&mut deck, &lens, Some(0), Some((0.2, 100.0)), 0.5).is_none() && deck.cue.is_none());

        // From further into the first: sought once, the arm staying till it's there.
        let mut deck = set_down(0.0);
        assert!(matches!(follow_cue(&mut deck, &lens, Some(0), Some((70.0, 100.0)), 0.0), Some(Action::Seek(0.0))));
        assert!(follow_cue(&mut deck, &lens, Some(0), Some((70.5, 100.0)), 0.5).is_none() && deck.cue == Some(0.0));
        assert!(follow_cue(&mut deck, &lens, Some(0), Some((0.1, 100.0)), 1.0).is_none() && deck.cue.is_none());

        // At the run-out: the last song's end, which isn't gone back to once it's over.
        let mut deck = set_down(1.0);
        assert!(matches!(follow_cue(&mut deck, &lens, Some(1), Some((5.0, 300.0)), 0.0), Some(Action::Seek(300.0))));
        assert!(follow_cue(&mut deck, &lens, Some(2), None, 0.5).is_none() && deck.cue.is_none());

        // A seek that never gets there doesn't hold the arm for good.
        let mut deck = set_down(0.5);
        assert!(follow_cue(&mut deck, &lens, Some(1), Some((5.0, 300.0)), 0.0).is_some());
        assert!(follow_cue(&mut deck, &lens, Some(1), Some((40.0, 300.0)), CUE_WAIT + 1.0).is_none() && deck.cue.is_none());
    }

    /// A picture of the deck playing an LP and of two bins, to look at the drawing:
    /// `YTM_SHOT=<file.png> cargo test -- --ignored deck_png`
    #[test]
    #[ignore = "writes a picture"]
    fn deck_png() {
        let (w, h) = (1240usize, 600usize);
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx, "Inter", &[]);
        let record = |i: usize, seven: bool| Record { title: format!("Record {i}"), subtitle: String::new(), thumbs: Vec::new(), target: Target::Album(format!("a{i}")), seven };
        let mut deck = Deck { record: Some(record(0, false)), motor: true, down: true, ..Default::default() };
        let songs = Songs { lengths: vec![643.0, 409.0, 432.0, 356.0, 412.0], titles: (1..=5).map(|i| format!("Song {i}")).collect(), at: 0.3 };
        let jazz: Vec<Record> = (0..14).map(|i| record(i, false)).collect();
        let singles: Vec<Record> = (20..30).map(|i| record(i, i % 3 != 0)).collect();
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32))), ..Default::default() };
        let mut textures = std::collections::HashMap::new();
        let mut last = None;
        for _ in 0..3 {
            let mut out = ctx.run_ui(input.clone(), |ui| {
                deck_ui(&mut deck, ui, Rect::from_min_size(pos2(20.0, 20.0), vec2(640.0, 500.0)), &songs);
                ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(700.0, 20.0), pos2(1220.0, 580.0))), |ui| {
                    bin(ui, &mut deck, "Jazz", &jazz);
                    ui.add_space(10.0);
                    bin(ui, &mut deck, "“the complete columbia studio recordings”", &singles);
                });
            });
            for (id, deltas) in &out.textures_delta.set {
                for delta in deltas {
                    let egui::ImageData::Color(img) = &delta.image;
                    let whole = textures.entry(*id).or_insert_with(|| (**img).clone());
                    match delta.pos {
                        Some([x0, y0]) => {
                            for y in 0..img.size[1] {
                                for x in 0..img.size[0] {
                                    whole.pixels[(y0 + y) * whole.size[0] + x0 + x] = img.pixels[y * img.size[0] + x];
                                }
                            }
                        }
                        None => *whole = (**img).clone(),
                    }
                }
            }
            out.textures_delta.clear();
            last = Some(out);
        }
        let out = last.unwrap();
        let mut px = vec![[0x12 as f32 / 255.0, 0x12 as f32 / 255.0, 0x16 as f32 / 255.0, 1.0]; w * h];
        for prim in ctx.tessellate(out.shapes, 1.0) {
            let egui::epaint::Primitive::Mesh(m) = prim.primitive else { continue };
            let tex = textures.get(&m.texture_id);
            let clip = prim.clip_rect.intersect(Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32)));
            for t in m.indices.chunks(3) {
                let [a, b, c] = [m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]];
                let area = (b.pos - a.pos).x * (c.pos - a.pos).y - (b.pos - a.pos).y * (c.pos - a.pos).x;
                if area.abs() < 1e-6 {
                    continue;
                }
                let lo = a.pos.min(b.pos).min(c.pos).max(clip.min);
                let hi = a.pos.max(b.pos).max(c.pos).min(clip.max);
                for y in lo.y.floor() as usize..hi.y.ceil() as usize {
                    for x in lo.x.floor() as usize..hi.x.ceil() as usize {
                        let q = pos2(x as f32 + 0.5, y as f32 + 0.5);
                        let wa = ((b.pos - q).x * (c.pos - q).y - (b.pos - q).y * (c.pos - q).x) / area;
                        let wb = ((c.pos - q).x * (a.pos - q).y - (c.pos - q).y * (a.pos - q).x) / area;
                        let wc = 1.0 - wa - wb;
                        if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                            continue;
                        }
                        let uv = a.uv.to_vec2() * wa + b.uv.to_vec2() * wb + c.uv.to_vec2() * wc;
                        let texel = tex.map_or([1.0; 4], |img: &egui::ColorImage| {
                            let tx = ((uv.x * img.size[0] as f32) as usize).min(img.size[0] - 1);
                            let ty = ((uv.y * img.size[1] as f32) as usize).min(img.size[1] - 1);
                            img.pixels[ty * img.size[0] + tx].to_array().map(|v| v as f32 / 255.0)
                        });
                        let (ca, cb, cc) = (a.color.to_array(), b.color.to_array(), c.color.to_array());
                        let src: [f32; 4] = std::array::from_fn(|k| (ca[k] as f32 * wa + cb[k] as f32 * wb + cc[k] as f32 * wc) / 255.0 * texel[k]);
                        let dst = &mut px[y * w + x];
                        for k in 0..4 {
                            dst[k] = src[k] + dst[k] * (1.0 - src[3]);
                        }
                    }
                }
            }
        }
        let img = image::RgbaImage::from_fn(w as u32, h as u32, |x, y| image::Rgba(px[y as usize * w + x as usize].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)));
        img.save(std::env::var("YTM_SHOT").unwrap_or_else(|_| "turntable.png".into())).unwrap();
    }
}

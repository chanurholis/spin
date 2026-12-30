//! The turntable's sums, once for both apps: where the platter and the arm are, what the
//! stylus is over, how fast the record turns. The desktop's are in `ui/turntable.rs`.
//! Lengths are in the points of whatever the deck is drawn in; angles in radians, from
//! the right and clockwise, as both canvases count them.

use std::f32::consts::{FRAC_PI_2, TAU};

/// The pitch fader's reach, either way.
const PITCH: f32 = 0.08;
/// A record's smooth rim, outside its first groove.
const RIM: f32 = 3.0;
/// How far past the edge the stylus may be set down and still start the record.
const PAST_EDGE: f32 = 12.0;
/// The room under the platter for the keys and, on an upright deck, the pitch fader.
const KEYS_UPRIGHT: f32 = 104.0;
/// Half a key, which is 44 high for a finger.
const HALF_KEY: f32 = 22.0;
/// The room round the platter of a wide deck, above it and before the keys.
const ROUND: f32 = 14.0;
/// A wide deck's width over its height: the first where height is short, the second where
/// there's more of it, so that a tablet's deck and its platter fill their column.
const WIDEST: f32 = 1.28;
const TALLEST: f32 = 1.1;

/// Where everything on the deck is. `x` and `y` count from the plinth's corner.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct DeckLayout {
    pub width: f32,
    pub height: f32,
    /// The keys and the fader are under each other (a phone held upright), not the fader
    /// at the side.
    pub upright: bool,
    pub platter_x: f32,
    pub platter_y: f32,
    pub platter_radius: f32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub arm_length: f32,
    /// The middle of the row of keys.
    pub keys_y: f32,
    /// The pitch fader's ends: slowest first.
    pub fader_x0: f32,
    pub fader_y0: f32,
    pub fader_x1: f32,
    pub fader_y1: f32,
}

/// A deck for the room there is: upright in a column, wide beside the rack.
#[uniffi::export]
pub fn deck_layout(room_width: f32, room_height: f32, upright: bool) -> DeckLayout {
    let (mut w, mut h) = if upright { (room_width, room_width * 0.8 + KEYS_UPRIGHT) } else { (room_width, room_width / TALLEST) };
    if h > room_height {
        h = room_height;
    }
    if !upright {
        w = w.min(h * WIDEST);
    }
    let keys_y = if upright { h - 34.0 } else { h - (h * 0.05 + HALF_KEY) };
    // What a wide deck has above its keys. The arm's weight, 2.7 radii from the left edge,
    // stays on the deck.
    let above = keys_y - HALF_KEY;
    let r = if upright { (w * 0.36).min((h - KEYS_UPRIGHT) / 2.2) } else { (above / 2.0 - ROUND).min(w / 2.72) }.max(1.0);
    let (x, y) = if upright { (w / 2.0 - r * 0.32, r * 1.12) } else { (r * 1.12, above / 2.0) };
    let (fader_x0, fader_y0, fader_x1, fader_y1) = if upright { (70.0, keys_y - 52.0, w - 20.0, keys_y - 52.0) } else { (w - h * 0.085, h * 0.48, w - h * 0.085, h * 0.92) };
    DeckLayout {
        width: w,
        height: h,
        upright,
        platter_x: x,
        platter_y: y,
        platter_radius: r,
        pivot_x: x + 1.3 * r,
        pivot_y: y - 0.55 * r,
        arm_length: 1.3f32.hypot(0.55) * r * 0.95,
        keys_y,
        fader_x0,
        fader_y0,
        fader_x1,
        fader_y1,
    }
}

/// A record's edge, the end of its grooves and its label, as parts of the platter's radius.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct RecordSize {
    pub edge: f32,
    pub run_out: f32,
    pub label: f32,
}

#[uniffi::export]
pub fn record_size(seven_inch: bool) -> RecordSize {
    if seven_inch { RecordSize { edge: 0.56, run_out: 0.36, label: 0.25 } } else { RecordSize { edge: 0.94, run_out: 0.38, label: 0.31 } }
}

/// The arm on its rest.
#[uniffi::export]
pub fn arm_rest() -> f32 {
    FRAC_PI_2
}

fn grooves(l: &DeckLayout, seven_inch: bool) -> (f32, f32) {
    let s = record_size(seven_inch);
    (s.edge * l.platter_radius - RIM, s.run_out * l.platter_radius)
}

/// The arm's angle with its stylus `radius` from the spindle.
fn arm_at(l: &DeckLayout, radius: f32) -> f32 {
    let (dx, dy) = (l.platter_x - l.pivot_x, l.platter_y - l.pivot_y);
    let d = dx.hypot(dy);
    let cos = (d * d + l.arm_length * l.arm_length - radius * radius) / (2.0 * d * l.arm_length);
    (dy.atan2(dx) - cos.clamp(-1.0, 1.0).acos()).rem_euclid(TAU)
}

/// The arm's angle with its stylus `place` through the record: 0 its first groove, 1 its
/// run-out.
#[uniffi::export]
pub fn arm_angle(layout: DeckLayout, seven_inch: bool, place: f32) -> f32 {
    let (outer, inner) = grooves(&layout, seven_inch);
    arm_at(&layout, outer - (outer - inner) * place.clamp(0.0, 1.0))
}

/// The angle a held arm can go to: no further than its rest or the run-out.
#[uniffi::export]
pub fn arm_reach(layout: DeckLayout, seven_inch: bool, angle: f32) -> f32 {
    angle.clamp(FRAC_PI_2, arm_angle(layout, seven_inch, 1.0).max(FRAC_PI_2))
}

/// How far through the record the stylus of an arm at `angle` is, or none when it's off it.
#[uniffi::export]
pub fn stylus_place(layout: DeckLayout, seven_inch: bool, angle: f32) -> Option<f32> {
    let (x, y) = (layout.pivot_x + angle.cos() * layout.arm_length, layout.pivot_y + angle.sin() * layout.arm_length);
    let r = (x - layout.platter_x).hypot(y - layout.platter_y);
    let (outer, inner) = grooves(&layout, seven_inch);
    (r <= outer + RIM + PAST_EDGE).then(|| ((outer - r) / (outer - inner)).clamp(0.0, 1.0))
}

/// A song of a record and how far into it, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct RecordSpot {
    pub song: u32,
    pub within: f32,
}

/// The songs share the grooves out by their lengths (seconds); one that has none takes the
/// others' mean.
fn lengths(durations: &[Option<u32>]) -> Vec<f32> {
    let known: Vec<f32> = durations.iter().flatten().map(|&d| d as f32).collect();
    let mean = if known.is_empty() { 1.0 } else { known.iter().sum::<f32>() / known.len() as f32 };
    durations.iter().map(|d| d.map_or(mean, |d| d as f32).max(1.0)).collect()
}

/// The song `place` through a record with songs of these lengths.
#[uniffi::export]
pub fn record_spot(durations: Vec<Option<u32>>, place: f32) -> RecordSpot {
    let lengths = lengths(&durations);
    let mut at = place.clamp(0.0, 1.0) * lengths.iter().sum::<f32>();
    for (i, &len) in lengths.iter().enumerate() {
        if at < len || i + 1 == lengths.len() {
            return RecordSpot { song: i as u32, within: (at / len).clamp(0.0, 1.0) };
        }
        at -= len;
    }
    RecordSpot { song: 0, within: 0.0 }
}

/// How far through the record a spot is: [`record_spot`]'s inverse.
#[uniffi::export]
pub fn record_place(durations: Vec<Option<u32>>, spot: RecordSpot) -> f32 {
    let lengths = lengths(&durations);
    let i = spot.song as usize;
    if i >= lengths.len() {
        return 0.0;
    }
    (lengths[..i].iter().sum::<f32>() + spot.within.clamp(0.0, 1.0) * lengths[i]) / lengths.iter().sum::<f32>()
}

/// Where the gaps between the songs are, as places through the record.
#[uniffi::export]
pub fn record_gaps(durations: Vec<Option<u32>>) -> Vec<f32> {
    let lengths = lengths(&durations);
    let total: f32 = lengths.iter().sum();
    let mut at = 0.0;
    lengths.iter().take(lengths.len().saturating_sub(1)).map(|len| { at += len; at / total }).collect()
}

/// How fast the platter turns (turns a second) with the motor on.
#[uniffi::export]
pub fn platter_speed(rpm45: bool, pitch: f32) -> f32 {
    (if rpm45 { 45.0 } else { 100.0 / 3.0 }) * (1.0 + pitch.clamp(-PITCH, PITCH)) / 60.0
}

/// How fast a record's music plays on it, and as much higher or lower: 1 for an LP at 33⅓
/// or a 7″ at 45 with the fader in the middle.
#[uniffi::export]
pub fn record_speed(seven_inch: bool, rpm45: bool, pitch: f32) -> f32 {
    platter_speed(rpm45, pitch) / platter_speed(seven_inch, 0.0)
}

/// The pitch for a fader at `along` its slot, 0 to 1. It rests in the middle.
#[uniffi::export]
pub fn fader_pitch(along: f32) -> f32 {
    let v = along.clamp(0.0, 1.0) * 2.0 - 1.0;
    if v.abs() < 0.06 { 0.0 } else { v * PITCH }
}

/// Where the fader is for a pitch: [`fader_pitch`]'s inverse.
#[uniffi::export]
pub fn fader_along(pitch: f32) -> f32 {
    (pitch / PITCH).clamp(-1.0, 1.0) / 2.0 + 0.5
}

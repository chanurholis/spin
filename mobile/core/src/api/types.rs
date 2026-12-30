//! What crosses to Swift and Kotlin. The names stay clear of the platforms' own
//! (`Collection`, `Link`, `Card`), so neither side needs qualifying.

use crate::backend;
use crate::model::{self, Card, ShelfKind, Target, Thumb};

/// A picture in the three sizes the apps draw: a row's, a card's and the player's.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Artwork {
    pub small: Option<String>,
    pub medium: Option<String>,
    pub large: Option<String>,
    /// A 16:9 picture with black bars above and below it, 4:3 in all: a square crop
    /// takes the middle three quarters of its height.
    pub boxed: bool,
}

impl Artwork {
    pub(crate) fn of(thumbs: &[Thumb]) -> Self {
        let at = |px: u32| model::pick(thumbs, px).map(|url| model::sized(url, px));
        let boxed = model::pick_thumb(thumbs, 544).is_some_and(|t| t.height > 0 && (1.2..=1.6).contains(&(t.width as f32 / t.height as f32)));
        Self { small: at(180), medium: at(544), large: at(1200), boxed }
    }

    fn thumbs(&self) -> Vec<Thumb> {
        let shape = |w: u32| (w, if self.boxed { w * 3 / 4 } else { w });
        [(&self.small, 180), (&self.medium, 544), (&self.large, 1200)]
            .into_iter()
            .filter_map(|(url, px)| {
                let (width, height) = shape(px);
                Some(Thumb { url: url.clone()?, width, height })
            })
            .collect()
    }
}

/// A name that opens a page, when it has an id.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct NamedLink {
    pub name: String,
    pub id: Option<String>,
}

impl From<&model::Link> for NamedLink {
    fn from(l: &model::Link) -> Self {
        Self { name: l.name.clone(), id: l.id.clone() }
    }
}

impl From<NamedLink> for model::Link {
    fn from(l: NamedLink) -> Self {
        Self { name: l.name, id: l.id }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Track {
    /// A YouTube video id, or `bc:` and a Bandcamp page.
    pub id: String,
    pub title: String,
    pub artists: Vec<NamedLink>,
    /// `artists` as a line of text.
    pub artist_line: String,
    pub album: Option<NamedLink>,
    /// Seconds.
    pub duration: Option<u32>,
    pub artwork: Artwork,
    pub number: Option<u16>,
    pub plays: Option<u64>,
    /// A video, not a song.
    pub video: bool,
    pub explicit: bool,
    /// The video a like of this song belongs to (see the desktop's `Track::stands_for`).
    pub stands_for: Option<String>,
}

impl From<&model::Track> for Track {
    fn from(t: &model::Track) -> Self {
        Self {
            id: t.id.clone(),
            title: t.title.clone(),
            artists: t.artists.iter().map(Into::into).collect(),
            artist_line: t.artist_line(),
            album: t.album.as_ref().map(Into::into),
            duration: t.duration,
            artwork: Artwork::of(&t.thumbs),
            number: t.track_nr,
            plays: t.plays,
            video: t.has_video(),
            explicit: t.explicit,
            stands_for: t.stands_for.clone(),
        }
    }
}

impl From<Track> for model::Track {
    fn from(t: Track) -> Self {
        Self {
            thumbs: t.artwork.thumbs(),
            id: t.id,
            title: t.title,
            artists: t.artists.into_iter().map(Into::into).collect(),
            album: t.album.map(Into::into),
            duration: t.duration,
            track_nr: t.number,
            plays: t.plays,
            music_video: false,
            video: t.video,
            explicit: t.explicit,
            stands_for: t.stands_for,
        }
    }
}

pub(crate) fn tracks(list: &[model::Track]) -> Vec<Track> {
    list.iter().map(Into::into).collect()
}

/// What a tile opens, or plays.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum TileTarget {
    Song { track: Track },
    Album { id: String },
    Playlist { id: String },
    Artist { id: String },
}

impl From<&Target> for TileTarget {
    fn from(t: &Target) -> Self {
        match t {
            Target::Song(track) => Self::Song { track: track.into() },
            Target::Album(id) => Self::Album { id: id.clone() },
            Target::Playlist(id) => Self::Playlist { id: id.clone() },
            Target::Artist(id) => Self::Artist { id: id.clone() },
        }
    }
}

impl From<TileTarget> for Target {
    fn from(t: TileTarget) -> Self {
        match t {
            TileTarget::Song { track } => Self::Song(track.into()),
            TileTarget::Album { id } => Self::Album(id),
            TileTarget::Playlist { id } => Self::Playlist(id),
            TileTarget::Artist { id } => Self::Artist(id),
        }
    }
}

/// An album, playlist, artist or song as a card.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Tile {
    pub title: String,
    pub subtitle: String,
    pub artwork: Artwork,
    /// Drawn as a circle (artists).
    pub round: bool,
    /// A single or an EP, which the turntable plays as a 7″ at 45 RPM.
    pub seven_inch: bool,
    pub target: TileTarget,
}

fn seven_inch(subtitle: &str) -> bool {
    let kind = subtitle.split(" • ").next().unwrap_or_default().trim().to_lowercase();
    matches!(kind.as_str(), "single" | "ep") || kind == crate::sources::bandcamp::SEVEN
}

impl From<&Card> for Tile {
    fn from(c: &Card) -> Self {
        let seven_inch = matches!(c.target, Target::Album(_)) && seven_inch(&c.subtitle);
        Self { title: c.title.clone(), subtitle: c.subtitle.clone(), artwork: Artwork::of(&c.thumbs), round: c.round, seven_inch, target: (&c.target).into() }
    }
}

pub(crate) fn tiles(cards: &[Card]) -> Vec<Tile> {
    cards.iter().map(Into::into).collect()
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum ShelfItems {
    Tiles { tiles: Vec<Tile> },
    Songs { tracks: Vec<Track> },
}

/// A titled row of a page.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Shelf {
    pub title: String,
    pub strapline: Option<String>,
    pub items: ShelfItems,
}

impl From<&model::Shelf> for Shelf {
    fn from(s: &model::Shelf) -> Self {
        let items = match &s.kind {
            ShelfKind::Cards(cards) => ShelfItems::Tiles { tiles: tiles(cards) },
            ShelfKind::Songs { tracks: list, .. } => ShelfItems::Songs { tracks: tracks(list) },
        };
        Self { title: s.title.clone(), strapline: s.strapline.clone(), items }
    }
}

pub(crate) fn shelves(list: &[model::Shelf]) -> Vec<Shelf> {
    list.iter().map(Into::into).collect()
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct HomeChip {
    pub title: String,
    /// What to ask Home for; none clears the pick.
    pub params: Option<String>,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct HomeFeed {
    pub chips: Vec<HomeChip>,
    pub shelves: Vec<Shelf>,
    pub next: Option<String>,
}

/// A row of a list, with what identifies its place in a playlist you own.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ListRow {
    pub track: Track,
    pub set_id: Option<String>,
}

pub(crate) fn rows(list: &[model::Track], set_ids: &[Option<String>]) -> Vec<ListRow> {
    list.iter().enumerate().map(|(i, t)| ListRow { track: t.into(), set_id: set_ids.get(i).cloned().flatten() }).collect()
}

/// An album's or a playlist's page.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TrackList {
    pub id: String,
    pub is_album: bool,
    /// As `Tile::seven_inch`.
    pub seven_inch: bool,
    pub title: String,
    pub subtitle: String,
    pub artists: Vec<NamedLink>,
    pub description: Option<String>,
    pub artwork: Artwork,
    pub rows: Vec<ListRow>,
    pub count: Option<u64>,
    /// Yours to edit.
    pub owned: bool,
    /// What saving it to the library takes.
    pub save_id: Option<String>,
    /// Its own mix, for the Radio button.
    pub mix: Option<String>,
    pub next: Option<String>,
}

impl TrackList {
    pub(crate) fn of(c: &backend::Collection, next: Option<String>) -> Self {
        Self {
            id: c.id.clone(),
            is_album: c.is_album,
            seven_inch: c.is_album && seven_inch(&c.subtitle),
            title: c.title.clone(),
            subtitle: c.subtitle.clone(),
            artists: c.artists.iter().map(Into::into).collect(),
            description: c.description.clone(),
            artwork: Artwork::of(&c.thumbs),
            rows: rows(&c.tracks, &c.set_ids),
            count: c.count,
            owned: c.owned,
            save_id: c.save_id.clone(),
            mix: c.mix.clone(),
            next,
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ListPage {
    pub rows: Vec<ListRow>,
    pub next: Option<String>,
}

/// Where the rest of an artist's releases of a kind are listed.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ReleaseSource {
    pub browse_id: String,
    pub params: String,
    pub next: Option<String>,
    pub single: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ReleaseShelf {
    pub title: String,
    pub tiles: Vec<Tile>,
    pub more: Option<ReleaseSource>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ArtistProfile {
    pub id: String,
    pub name: String,
    pub banner: Option<String>,
    pub subscribers: Option<u64>,
    pub monthly_audience: Option<u64>,
    pub subscribed: bool,
    /// What subscribing takes; none where it can't be done.
    pub channel_id: Option<String>,
    pub mix: Option<String>,
    pub description: Option<String>,
    pub top: Vec<Track>,
    pub top_playlist: Option<String>,
    pub releases: Vec<ReleaseShelf>,
    pub videos: Vec<Tile>,
    pub playlists: Vec<Tile>,
    pub similar: Vec<Tile>,
}

impl From<&backend::ArtistPage> for ArtistProfile {
    fn from(p: &backend::ArtistPage) -> Self {
        let more = |load: &backend::ArtistReleaseLoad| match load {
            backend::ArtistReleaseLoad::Ready(s) => Some(ReleaseSource { browse_id: s.browse_id.clone(), params: s.params.clone(), next: s.continuation.clone(), single: s.single }),
            _ => None,
        };
        Self {
            id: p.id.clone(),
            name: p.name.clone(),
            // Banners are wide: the size asked for keeps their shape.
            banner: model::pick(&p.banner, 1200).map(|url| model::sized_for(url, 1200, true)),
            subscribers: p.subscribers,
            monthly_audience: p.monthly_audience,
            subscribed: p.subscribed,
            channel_id: p.channel_id.clone(),
            mix: p.mix.clone(),
            description: p.description.clone(),
            top: tracks(&p.top),
            top_playlist: p.top_playlist.clone(),
            releases: p.releases.iter().map(|r| ReleaseShelf { title: r.title.clone(), tiles: tiles(&r.cards), more: more(&r.load) }).collect(),
            videos: tiles(&p.videos),
            playlists: tiles(&p.playlists),
            similar: tiles(&p.similar),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TilePage {
    pub title: Option<String>,
    pub tiles: Vec<Tile>,
    pub next: Option<String>,
}

/// A titled bin of records in the turntable's rack.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RackBin {
    pub title: String,
    pub records: Vec<Tile>,
}

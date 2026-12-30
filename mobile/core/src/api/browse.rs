//! Pages: Home, search, albums, artists, Bandcamp, the turntable's rack, links.

use super::*;
use crate::backend::{ArtistReleaseSource, ArtistReleaseLoad, ArtistReleaseShelf};
use crate::sources::bandcamp;
use crate::{jam, link, ytm};

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchKind {
    Songs,
    Videos,
    Albums,
    Artists,
    Playlists,
}

/// A search's own answer: what the words most likely mean, and the first of each kind.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchOverview {
    pub top: Option<Tile>,
    /// The results are for these words instead of the ones typed.
    pub showing_for: Option<String>,
    pub did_you_mean: Option<String>,
    pub songs: Vec<Track>,
    pub artists: Vec<Tile>,
    pub albums: Vec<Tile>,
    pub playlists: Vec<Tile>,
}

/// A page of one kind of result: `tracks` for songs and videos, `tiles` for the others.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchPage {
    pub tracks: Vec<Track>,
    pub tiles: Vec<Tile>,
    pub next: Option<String>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchHint {
    pub text: String,
    /// One of the account's past searches.
    pub past: bool,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchHints {
    pub hints: Vec<SearchHint>,
    pub tiles: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MoodTile {
    pub title: String,
    pub params: String,
    /// ARGB.
    pub color: u32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MoodShelf {
    pub title: String,
    pub moods: Vec<MoodTile>,
}

/// What Search shows before anything is typed.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ExplorePage {
    pub new_albums: Vec<Tile>,
    pub top: Vec<Track>,
    pub charts: Vec<Tile>,
    pub moods: Vec<MoodShelf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BandcampFormat {
    All,
    Digital,
    Vinyl,
    Cd,
    Cassette,
}

#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BandcampList {
    /// What sells most now.
    Discover { format: BandcampFormat },
    /// What sells most now on vinyl, in one of [`bandcamp_genres`].
    Genre { tag: String },
    Search { query: String },
    /// An artist's or a label's releases.
    Artist { id: String },
    /// Bandcamp Radio's shows.
    Radio,
}

impl TryFrom<BandcampList> for bandcamp::List {
    type Error = anyhow::Error;

    fn try_from(l: BandcampList) -> anyhow::Result<Self> {
        Ok(match l {
            BandcampList::Discover { format } => Self::Discover(match format {
                BandcampFormat::All => bandcamp::Format::All,
                BandcampFormat::Digital => bandcamp::Format::Digital,
                BandcampFormat::Vinyl => bandcamp::Format::Vinyl,
                BandcampFormat::Cd => bandcamp::Format::Cd,
                BandcampFormat::Cassette => bandcamp::Format::Cassette,
            }),
            BandcampList::Genre { tag } => Self::Genre(bandcamp::GENRES.iter().find(|g| g.0 == tag).ok_or_else(|| anyhow::anyhow!("no genre {tag}"))?.0),
            BandcampList::Search { query } => Self::Search(query),
            BandcampList::Artist { id } => Self::Artist(id),
            BandcampList::Radio => Self::Radio,
        })
    }
}

/// The genres Bandcamp's side of the rack has a bin for.
#[uniffi::export]
pub fn bandcamp_genres() -> Vec<CodeName> {
    bandcamp::GENRES.iter().map(|g| CodeName { code: g.0.to_owned(), name: g.1().to_owned() }).collect()
}

/// Whether an id is Bandcamp's: what only YouTube Music can do (likes, its playlists,
/// Listen together) isn't offered for it.
#[uniffi::export]
pub fn is_bandcamp(id: String) -> bool {
    bandcamp::is_id(&id)
}

/// Where a link or typed code leads.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum Destination {
    Song { track: Track },
    Album { id: String },
    Playlist { id: String },
    Artist { id: String },
    Room { code: String },
}

impl Shared {
    async fn overview(&self, query: &str) -> anyhow::Result<SearchOverview> {
        let auth = self.signed_in();
        let (lead, songs) = tokio::join!(ytm::search_lead(&self.api, query, auth), ytm::search_songs(&self.api, query, auth));
        // One of the two is enough for a page.
        let (lead, songs) = match (lead, songs) {
            (Err(e), Err(_)) => return Err(e),
            (lead, songs) => (lead.unwrap_or_default(), songs.unwrap_or_default()),
        };
        let (showing_for, did_you_mean) = match lead.spelling {
            Some(ytm::Spelling::ShowingFor(s)) => (Some(s), None),
            Some(ytm::Spelling::DidYouMean(s)) => (None, Some(s)),
            None => (None, None),
        };
        Ok(SearchOverview {
            top: lead.top.as_ref().map(Into::into),
            showing_for,
            did_you_mean,
            songs: tracks(&songs),
            artists: tiles(&lead.artists),
            albums: tiles(&lead.albums),
            playlists: tiles(&lead.playlists),
        })
    }

    async fn search(&self, query: &str, kind: SearchKind, next: Option<&str>) -> anyhow::Result<SearchPage> {
        let auth = self.signed_in();
        let page = |p: ytm::SearchPage| SearchPage { tracks: tracks(&p.tracks), tiles: vec![], next: p.continuation };
        let filter = match (kind, next) {
            (_, Some(token)) => return ytm::search_more(&self.api, token, auth).await.map(page),
            (SearchKind::Songs, _) => return ytm::search_songs_page(&self.api, query, auth).await.map(page),
            (SearchKind::Videos, _) => return ytm::search_videos_page(&self.api, query, auth).await.map(page),
            (SearchKind::Albums, _) => ytm::Filter::Albums,
            (SearchKind::Artists, _) => ytm::Filter::Artists,
            (SearchKind::Playlists, _) => ytm::Filter::Playlists,
        };
        let mut cards = ytm::search_cards(&self.api, query, filter, auth).await?;
        if kind == SearchKind::Playlists {
            // The listeners' own lists are a search of their own. Without them, the page
            // still has YouTube Music's.
            cards.extend(ytm::search_cards(&self.api, query, ytm::Filter::Community, auth).await.unwrap_or_default());
        }
        Ok(SearchPage { tracks: vec![], tiles: tiles(&cards), next: None })
    }

    async fn explore(&self) -> anyhow::Result<ExplorePage> {
        let auth = self.signed_in();
        let (new, charts, moods) = tokio::join!(ytm::new_albums(&self.api, auth), ytm::charts(&self.api), ytm::moods(&self.api, auth));
        if let (Err(_), Err(_), Err(_)) = (&new, &charts, &moods) {
            new?;
            anyhow::bail!("unreachable: every part failed");
        }
        let (top, playlists) = charts.map(|c| (c.top, c.playlists)).unwrap_or_default();
        Ok(ExplorePage {
            new_albums: tiles(&new.unwrap_or_default()),
            top: tracks(&top),
            charts: tiles(&playlists),
            moods: moods
                .unwrap_or_default()
                .into_iter()
                .map(|g| MoodShelf { title: g.title, moods: g.moods.into_iter().map(|m| MoodTile { title: m.title, params: m.params, color: m.color }).collect() })
                .collect(),
        })
    }

    async fn rack(&self) -> anyhow::Result<Vec<RackBin>> {
        let bins = ytm::genre_albums(&self.api, self.signed_in()).await?;
        Ok(bins.iter().map(|(title, cards)| RackBin { title: title.clone(), records: tiles(cards) }).collect())
    }

    async fn destination(&self, text: &str) -> anyhow::Result<Option<Destination>> {
        if let Some(code) = jam::normalize_code(text) {
            return Ok(Some(Destination::Room { code }));
        }
        let page = |t: model::Target| match t {
            model::Target::Song(track) => Destination::Song { track: (&track).into() },
            model::Target::Album(id) => Destination::Album { id },
            model::Target::Playlist(id) => Destination::Playlist { id },
            model::Target::Artist(id) => Destination::Artist { id },
        };
        Ok(match link::parse(text) {
            None => None,
            Some(link::Link::Jam(code)) => Some(Destination::Room { code }),
            Some(link::Link::Page(target)) => Some(page(target)),
            Some(link::Link::Resolve(url)) => ytm::resolve(&self.api, &url).await?.map(page),
            Some(link::Link::Song { id, .. }) => ytm::song(&self.api, &id, self.signed_in()).await?.map(|t| Destination::Song { track: (&t).into() }),
        })
    }
}

#[uniffi::export]
impl SpinCore {
    /// Home, or one of its chips' moods.
    pub async fn home(&self, params: Option<String>, videos: bool) -> Result<HomeFeed, CoreError> {
        let s = self.shared.clone();
        run(async move { ytm::home(&s.api, params.as_deref(), s.signed_in(), videos).await.map(feed) }).await
    }

    pub async fn home_more(&self, next: String, videos: bool) -> Result<HomeFeed, CoreError> {
        let s = self.shared.clone();
        run(async move { ytm::home_more(&s.api, &next, s.signed_in(), videos).await.map(feed) }).await
    }

    pub async fn explore(&self) -> Result<ExplorePage, CoreError> {
        let s = self.shared.clone();
        run(async move { s.explore().await }).await
    }

    /// A mood's or a genre's playlists.
    pub async fn mood(&self, params: String) -> Result<Vec<Shelf>, CoreError> {
        let s = self.shared.clone();
        run(async move { Ok(shelves(&ytm::mood(&s.api, &params, s.signed_in()).await?.shelves)) }).await
    }

    pub async fn search_hints(&self, input: String) -> Result<SearchHints, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let (hints, cards) = ytm::suggestions(&s.api, &input, s.signed_in()).await?;
            Ok(SearchHints { hints: hints.into_iter().map(|h| SearchHint { past: h.forget.is_some(), text: h.text }).collect(), tiles: tiles(&cards) })
        })
        .await
    }

    pub async fn search_overview(&self, query: String) -> Result<SearchOverview, CoreError> {
        let s = self.shared.clone();
        run(async move { s.overview(&query).await }).await
    }

    /// One kind of result, from its start or from `next` (songs and videos have more).
    pub async fn search(&self, query: String, kind: SearchKind, next: Option<String>) -> Result<SearchPage, CoreError> {
        let s = self.shared.clone();
        run(async move { s.search(&query, kind, next.as_deref()).await }).await
    }

    /// An album or a single, YouTube Music's or Bandcamp's.
    pub async fn album(&self, id: String) -> Result<TrackList, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let page = if bandcamp::is_id(&id) { bandcamp::album(&id).await? } else { ytm::album(&s.api, &id).await? };
            Ok(TrackList::of(&page, None))
        })
        .await
    }

    /// A playlist's first page: `playlist_more` has the rest.
    pub async fn playlist(&self, id: String) -> Result<TrackList, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let (page, next, _) = ytm::playlist_start(&s.api, &id, s.signed_in(), None).await?;
            Ok(TrackList::of(&page, next))
        })
        .await
    }

    pub async fn playlist_more(&self, next: String) -> Result<ListPage, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let (list, set_ids, next) = ytm::playlist_more(&s.api, &next, s.signed_in()).await?;
            Ok(ListPage { rows: rows(&list, &set_ids), next })
        })
        .await
    }

    pub async fn artist(&self, id: String) -> Result<ArtistProfile, CoreError> {
        let s = self.shared.clone();
        run(async move { Ok((&ytm::artist(&s.api, &id, s.signed_in()).await?).into()) }).await
    }

    pub async fn artist_releases(&self, artist: NamedLink, from: ReleaseSource) -> Result<ReleaseShelf, CoreError> {
        let s = self.shared.clone();
        run(async move {
            let source = ArtistReleaseSource { browse_id: from.browse_id, params: from.params, continuation: from.next, single: from.single };
            let page = ytm::artist_releases(&s.api, &source, s.signed_in()).await?;
            // As the desktop adds a page: its cards get the kind and the artist they lack.
            let mut shelf = ArtistReleaseShelf { title: String::new(), cards: vec![], load: ArtistReleaseLoad::Loading(source) };
            shelf.finish(Some(page), &artist.into());
            let more = match shelf.load {
                ArtistReleaseLoad::Ready(s) => Some(ReleaseSource { browse_id: s.browse_id, params: s.params, next: s.continuation, single: s.single }),
                _ => None,
            };
            Ok(ReleaseShelf { title: shelf.title, tiles: tiles(&shelf.cards), more })
        })
        .await
    }

    /// Songs like this one, or with `mix` a list's own radio.
    pub async fn radio(&self, song: String, mix: Option<String>) -> Result<Vec<Track>, CoreError> {
        let s = self.shared.clone();
        run(async move { Ok(tracks(&ytm::radio(&s.api, &song, mix.as_deref(), s.signed_in(), 50).await?)) }).await
    }

    pub async fn related(&self, song: String) -> Result<Vec<Shelf>, CoreError> {
        let s = self.shared.clone();
        run(async move { Ok(shelves(&ytm::related(&s.api, &song, s.signed_in()).await?)) }).await
    }

    pub async fn bandcamp(&self, list: BandcampList, next: Option<String>) -> Result<TilePage, CoreError> {
        run(async move {
            let page = bandcamp::list(&list.try_into()?, next.as_deref()).await?;
            Ok(TilePage { title: page.title, tiles: tiles(&page.cards), next: page.next })
        })
        .await
    }

    /// YouTube Music's genres as bins of records, for the turntable.
    pub async fn rack(&self) -> Result<Vec<RackBin>, CoreError> {
        let s = self.shared.clone();
        run(async move { s.rack().await }).await
    }

    /// Where a shared link, or a room's code, leads. None when it's neither.
    pub async fn open_link(&self, text: String) -> Result<Option<Destination>, CoreError> {
        let s = self.shared.clone();
        run(async move { s.destination(&text).await }).await
    }
}

fn feed(p: ytm::HomePage) -> HomeFeed {
    HomeFeed { chips: p.chips.into_iter().map(|c| HomeChip { title: c.title, params: c.params, selected: c.selected }).collect(), shelves: shelves(&p.shelves), next: p.continuation }
}

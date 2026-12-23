//! Bandcamp as a source: the one the list starts with, until the user saves a list of
//! their own, and added again by the address `bandcamp.com`. It's asked as an add-on is
//! (`super::ask`): its answers are put in an add-on's words (`tracks`, `url`), so what
//! comes back is judged as every source's is.
//!
//! A search is the one Bandcamp's own search box makes. A track's audio is the 128 kbps
//! MP3 its page plays, named in the page's `data-tralbum`. A track whose page doesn't
//! play it gives no address, and the next one that's the song is asked.
//!
//! The app's Bandcamp side (the source switch by the account button) shows its lists
//! (`list`): releases by format, a search, an artist's releases and Bandcamp Radio. Its
//! releases open as albums (`album`) whose songs play from Bandcamp itself (`found`), not
//! looked for on YouTube. They're told by their ids: `ID` and the page's address, or
//! `ID`, `radio:` and the show's number.

use std::time::Duration;

use anyhow::Context;
use reqwest::header::HeaderMap;
use serde_json::{Value, json};
use url::Url;

use super::{Class, Fail, Found, Manifest, REQUEST, UserSource, body, client, fetch, tidy};
use crate::backend::Collection;
use crate::model::{Card, Link, Target, Thumb, Track};

const BASE: &str = "https://bandcamp.com";
const SEARCH: &str = "https://bandcamp.com/api/bcsearch_public_api/1/autocomplete_elastic";
const DISCOVER: &str = "https://bandcamp.com/api/discover/1/discover_web";
const SHOWS: &str = "https://bandcamp.com/api/bcweekly/3/list";
const SHOW: &str = "https://bandcamp.com/api/bcweekly/3/get";
/// How many of Bandcamp Radio's shows are listed, the newest first, of a thousand or so.
const SHOWN: usize = 120;
/// What starts the id of a page of Bandcamp's (a release's or a track's) in the app, with
/// the page's address after it: never one of YouTube's ids, which have no `:`.
const ID: &str = "bc:";

/// The page a Bandcamp id stands for, or `None` for any other id.
pub fn page(id: &str) -> Option<&str> {
    id.strip_prefix(ID)
}

/// Whether `id` is Bandcamp's: a song or release that YouTube knows nothing of.
pub fn is_id(id: &str) -> bool {
    page(id).is_some()
}

/// The number of the Bandcamp Radio show with the id `id`.
fn show(id: &str) -> Option<&str> {
    page(id)?.strip_prefix("radio:")
}

/// What a release is sold as: the discover page's formats, by its `category_id`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Format {
    #[default]
    All = 0,
    Digital = 1,
    Vinyl = 2,
    Cd = 3,
    Cassette = 4,
}

impl Format {
    pub const ALL: [Format; 5] = [Format::All, Format::Digital, Format::Vinyl, Format::Cd, Format::Cassette];

    pub fn label(self) -> &'static str {
        match self {
            Format::All => tr!("bandcamp-format-all"),
            Format::Digital => tr!("bandcamp-format-digital"),
            Format::Vinyl => tr!("bandcamp-format-vinyl"),
            Format::Cd => tr!("bandcamp-format-cd"),
            Format::Cassette => tr!("bandcamp-format-cassette"),
        }
    }
}

/// A genre tag, with its name.
type Genre = (&'static str, fn() -> &'static str);

/// Bandcamp's genre tags the turntable's crate has a bin for, with their names.
pub const GENRES: [Genre; 10] = [
    ("rock", || tr!("turntable-genre-rock")),
    ("electronic", || tr!("turntable-genre-electronic")),
    ("hip-hop-rap", || tr!("turntable-genre-hip-hop")),
    ("jazz", || tr!("turntable-genre-jazz")),
    ("r-b-soul", || tr!("turntable-genre-soul")),
    ("pop", || tr!("turntable-genre-pop")),
    ("punk", || tr!("turntable-genre-punk")),
    ("metal", || tr!("turntable-genre-metal")),
    ("folk", || tr!("turntable-genre-folk")),
    ("experimental", || tr!("turntable-genre-experimental")),
];

/// One of Bandcamp's lists, which a page of the app shows as cards.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum List {
    /// What sells most now, in one format.
    Discover(Format),
    /// What sells most now on vinyl with this genre tag (one of `GENRES`).
    Genre(&'static str),
    Search(String),
    /// The releases of the artist (or label) with this id.
    Artist(String),
    /// Bandcamp Radio's shows.
    Radio,
}

/// What a `List` has: its cards, its name where it has one of its own (an artist's), and
/// where the next ones are, for `list`, while there are more.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listed {
    pub title: Option<String>,
    pub cards: Vec<Card>,
    pub next: Option<String>,
}

/// `list`, from its start or from `next` (the `Listed::next` of the cards before).
pub async fn list(list: &List, next: Option<&str>) -> anyhow::Result<Listed> {
    Ok(match list {
        List::Discover(format) => discover(*format, &[], next).await?,
        List::Genre(tag) => discover(Format::Vinyl, &[tag], next).await?,
        List::Search(q) => {
            let v = post(SEARCH, &json!({ "search_text": q.trim(), "search_filter": "", "full_page": true, "fan_id": null }), REQUEST).await?;
            Listed { cards: hits(&v), ..Default::default() }
        }
        List::Artist(id) => {
            let root = Url::parse(page(id).context("not a Bandcamp page")?)?;
            let html = page_of(root.join("/music")?.as_str(), REQUEST).await?;
            Listed { title: site_name(&html), cards: releases(&root, &html), next: None }
        }
        List::Radio => {
            let v: Value = serde_json::from_str(&page_of(SHOWS, REQUEST).await?)?;
            Listed { cards: shows(&v), ..Default::default() }
        }
    })
}

/// What sells most now in `format` with all of `tags`, from its start or from `next`.
async fn discover(format: Format, tags: &[&str], next: Option<&str>) -> anyhow::Result<Listed> {
    let asked = json!({ "category_id": format as u32, "tag_norm_names": tags, "geoname_id": 0, "slice": "top", "time_facet_id": null, "cursor": next.unwrap_or("*"), "size": 48, "include_result_types": ["a"] });
    let v = post(DISCOVER, &asked, REQUEST).await?;
    let cards = cards(&v);
    let next = v.get("cursor").and_then(Value::as_str).filter(|_| !cards.is_empty()).map(str::to_owned);
    Ok(Listed { title: None, cards, next })
}

/// Whether `base`, a source's address, is Bandcamp's.
pub(super) fn is(base: &Url) -> bool {
    base.host_str().is_some_and(|host| matches!(tidy(host).as_str(), "bandcamp.com" | "www.bandcamp.com"))
}

/// Bandcamp in the list, switched on.
pub(super) fn source() -> UserSource {
    let m = manifest();
    UserSource { url: BASE.to_owned(), name: m.name, id: m.id, enabled: true, allow_downloads: m.allow_downloads }
}

/// What an add-on's manifest would say: it has no settings, and its files may be saved.
pub(super) fn manifest() -> Manifest {
    Manifest { id: "bandcamp".to_owned(), name: "Bandcamp".to_owned(), stream: true, settings: Vec::new(), allow_downloads: true }
}

/// A search for tracks, as an add-on's `/search` answers.
pub(super) async fn search(title: &str, artist: &str, wait: Duration) -> Result<Value, Fail> {
    let q = format!("{title} {artist}");
    let asked = json!({ "search_text": q.trim(), "search_filter": "t", "full_page": false, "fan_id": null });
    Ok(tracks(&post(SEARCH, &asked, wait).await?))
}

/// The audio of the track at `page` (a hit's id), as an add-on's `/stream` answers.
pub(super) async fn stream(page: &str, wait: Duration) -> Result<Value, Fail> {
    let html = page_of(page, wait).await?;
    let tralbum = tralbum(&html);
    Ok(json!({ "url": tralbum.as_ref().and_then(audio), "duration": tralbum.as_ref().and_then(|t| t.pointer("/trackinfo/0/duration")), "format": "mp3", "bitrate": 128 }))
}

/// The audio of the song with the Bandcamp id `id`, from its own page, with no search;
/// `None` for any other id, or when `skip` leaves Bandcamp out (`Found::mark`). It says
/// how long the song is: a show's card doesn't, and playback won't open a file of
/// unknown length.
pub async fn found(id: &str, skip: impl Fn(u64) -> bool) -> Option<Found> {
    let page = page(id)?;
    if skip(super::mark(BASE)) {
        return None;
    }
    let v = match show(id) {
        Some(n) => radio_stream(n).await,
        None => stream(page, REQUEST).await,
    };
    let v = v.inspect_err(|e| log::info!("source Bandcamp: {e}")).ok()?;
    let url = super::audio_url(v.get("url")?.as_str()?, false)?;
    let mp3 = || Some("mp3".to_owned());
    Some(Found { source: "Bandcamp".to_owned(), source_id: "bandcamp".to_owned(), url, local: false, duration: seconds(v.get("duration")), codec: mp3(), container: mp3(), sample_rate: None, bit_depth: None, bitrate: Some(128), keys: Default::default(), base: BASE.to_owned() })
}

/// A Bandcamp Radio show's audio, as an add-on's `/stream` answers.
async fn radio_stream(n: &str) -> Result<Value, Fail> {
    let mut url = Url::parse(SHOW).map_err(|_| Fail::Refused)?;
    url.query_pairs_mut().append_pair("id", n);
    let v: Value = serde_json::from_str(&page_of(url.as_str(), REQUEST).await?).map_err(|_| Fail::Unusable)?;
    Ok(json!({ "url": v.pointer("/audio_stream/mp3-128"), "duration": v.get("audio_duration"), "format": "mp3", "bitrate": 128 }))
}

/// The release (or the single track) with the Bandcamp id `id`, as an album's page.
pub async fn album(id: &str) -> anyhow::Result<Collection> {
    let url = Url::parse(page(id).context("not a Bandcamp page")?)?;
    let html = page_of(url.as_str(), REQUEST).await?;
    Ok(collection(&url, &tralbum(&html).context("not a release's page")?))
}

/// A JSON answer from one of Bandcamp's own addresses.
async fn post(url: &str, asked: &Value, wait: Duration) -> Result<Value, Fail> {
    let answer = async {
        // A fixed address on the internet, so none of `fetch`'s checks has anything to check.
        let http = client(Class::Public).ok_or(Fail::Unreachable)?;
        let resp = http.post(url).json(asked).send().await.map_err(|_| Fail::Unreachable)?;
        serde_json::from_slice::<Value>(&body(resp).await?).map_err(|_| Fail::Unusable)
    };
    tokio::time::timeout(wait, answer).await.unwrap_or(Err(Fail::Slow))
}

/// A release's or a track's page, fetched as a source's audio is (`fetch`): artists on
/// their own domain are on any `https` address, never on this computer or the home network.
async fn page_of(page: &str, wait: Duration) -> Result<String, Fail> {
    let url = Url::parse(page).map_err(|_| Fail::Refused)?;
    let answer = async { body(fetch(url, false, &HeaderMap::new()).await?).await };
    let html = tokio::time::timeout(wait, answer).await.unwrap_or(Err(Fail::Slow))?;
    Ok(String::from_utf8_lossy(&html).into_owned())
}

/// A release's cover, in the two sizes Bandcamp has that cards and pages want.
fn art(id: u64) -> Vec<Thumb> {
    [(2, 350), (10, 1200)].map(|(size, px)| Thumb { url: format!("https://f4.bcbits.com/img/a{id}_{size}.jpg"), width: px, height: px }).into()
}

/// A picture that isn't a release's cover (an artist's, a show's), by its number, in the
/// sizes cards want.
fn image(id: u64) -> Vec<Thumb> {
    [(2, 350), (10, 1200)].map(|(size, px)| Thumb { url: format!("https://f4.bcbits.com/img/{id:010}_{size}.jpg"), width: px, height: px }).into()
}

/// `url` without what it was reached by (`?from=discover_page`), so a release has one id.
fn plain(url: &str) -> Option<String> {
    let mut u = Url::parse(url).ok()?;
    u.set_query(None);
    u.set_fragment(None);
    Some(u.into())
}

/// What a release's card starts with when it's sold on vinyl only as 7" records.
pub const SEVEN: &str = "7″";

/// Whether `release` is sold on vinyl only as 7" records: its packages' names say so.
fn seven_inch(release: &Value) -> bool {
    let packages = release.get("packageInfo").and_then(Value::as_array).into_iter().flatten();
    let vinyl: Vec<&str> = packages.filter(|p| p.get("format").and_then(Value::as_str) == Some("vinyl")).filter_map(|p| p.get("title")?.as_str()).collect();
    !vinyl.is_empty() && vinyl.iter().all(|t| ["7\"", "7”", "7″", "7-inch", "7 inch", "7in"].iter().any(|s| t.to_lowercase().contains(s)))
}

/// Home's cards for the releases the discover page lists.
fn cards(v: &Value) -> Vec<Card> {
    let releases = v.get("results").and_then(Value::as_array).into_iter().flatten();
    releases
        .filter_map(|r| {
            let by = r.get("albumArtist").and_then(Value::as_str).or_else(|| r.get("bandName")?.as_str())?;
            Some(Card {
                title: r.get("title")?.as_str()?.to_owned(),
                subtitle: if seven_inch(r) { format!("{SEVEN} • {by}") } else { by.to_owned() },
                thumbs: art(r.pointer("/primaryImage/imageId")?.as_u64()?),
                target: Target::Album(format!("{ID}{}", plain(r.get("itemUrl")?.as_str()?)?)),
                round: false,
                links: Vec::new(),
                album: None,
            })
        })
        .collect()
}

/// A search's albums, tracks and artists, in Bandcamp's order.
fn hits(v: &Value) -> Vec<Card> {
    let results = v.pointer("/auto/results").and_then(Value::as_array).into_iter().flatten();
    results
        .filter_map(|r| {
            let text = |key| r.get(key).and_then(Value::as_str).map(str::to_owned);
            let name = text("name")?;
            let by = text("band_name").unwrap_or_default();
            let thumbs = match r.get("art_id").and_then(Value::as_u64) {
                Some(art_id) => art(art_id),
                // An artist's picture, at the size Bandcamp gave and at its largest.
                None => text("img").into_iter().flat_map(|img| [Thumb { url: img.replace("_23.jpg", "_10.jpg"), width: 1200, height: 1200 }, Thumb { url: img, width: 100, height: 100 }]).collect(),
            };
            let (target, round) = match r.get("type").and_then(Value::as_str)? {
                "a" => (Target::Album(format!("{ID}{}", plain(&text("item_url_path")?)?)), false),
                "t" => (Target::Song(Track { id: format!("{ID}{}", plain(&text("item_url_path")?)?), title: name.clone(), artists: vec![Link { name: by.clone(), id: None }], thumbs: thumbs.clone(), ..Default::default() }), false),
                "b" => (Target::Artist(format!("{ID}{}", plain(&text("item_url_root")?)?.trim_end_matches('/'))), true),
                _ => return None,
            };
            Some(Card { title: name, subtitle: by, thumbs, target, round, links: Vec::new(), album: text("album_name") })
        })
        .collect()
}

/// Bandcamp Radio's newest shows, each a song card that plays the show.
fn shows(v: &Value) -> Vec<Card> {
    let all = v.get("results").and_then(Value::as_array).into_iter().flatten();
    all.take(SHOWN)
        .filter_map(|r| {
            let title = r.get("title")?.as_str()?.to_owned();
            let guest = r.get("subtitle").and_then(Value::as_str).unwrap_or_default().to_owned();
            let thumbs = image(r.get("image_id")?.as_u64()?);
            let when = r.get("date").and_then(Value::as_str).map(|d| d.split(' ').take(3).collect::<Vec<_>>().join(" ")).unwrap_or_default();
            let track = Track { id: format!("{ID}radio:{}", r.get("id")?.as_u64()?), title: title.clone(), artists: vec![Link { name: guest.clone(), id: None }], thumbs: thumbs.clone(), ..Default::default() };
            let subtitle = [guest.as_str(), when.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" • ");
            Some(Card { title, subtitle, thumbs, target: Target::Song(track), round: false, links: Vec::new(), album: None })
        })
        .collect()
}

/// The artist's (or label's) name, as its pages name the site.
fn site_name(html: &str) -> Option<String> {
    const META: &str = r#"<meta property="og:site_name" content=""#;
    let start = html.find(META)? + META.len();
    let name = &html[start..start + html[start..].find('"')?];
    Some(name.replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")).filter(|n| !n.is_empty())
}

/// The releases on an artist's `/music` page (at `root`), as cards that open them.
fn releases(root: &Url, html: &str) -> Vec<Card> {
    let attr = |item: &str, name: &str| -> Option<String> {
        let start = item.find(name)? + name.len();
        Some(item[start..start + item[start..].find('"')?].to_owned())
    };
    let by = site_name(html).unwrap_or_default();
    html.split("class=\"music-grid-item")
        .skip(1)
        .filter_map(|item| {
            let item = &item[..item.find("</li>").unwrap_or(item.len())];
            let href = attr(item, "<a href=\"")?;
            // A picture further down the grid comes in as it scrolls into view.
            let img = attr(item, "data-original=\"").or_else(|| attr(item, "<img src=\""))?;
            let title_at = item.find("<p class=\"title\">")? + "<p class=\"title\">".len();
            let title = &item[title_at..];
            let title = title[..title.find("<br").or_else(|| title.find("</p>"))?].trim().replace("&amp;", "&").replace("&#39;", "'").replace("&quot;", "\"");
            let url = plain(root.join(&href).ok()?.as_str())?;
            Some(Card { title, subtitle: by.clone(), thumbs: vec![Thumb { url: img.replace("_2.jpg", "_10.jpg"), width: 1200, height: 1200 }, Thumb { url: img, width: 350, height: 350 }], target: Target::Album(format!("{ID}{url}")), round: false, links: Vec::new(), album: None })
        })
        .collect()
}

/// The page at `url` as an album, of the tracks it plays: one it doesn't (some artists
/// let none be heard before buying) would only fail to start.
fn collection(url: &Url, v: &Value) -> Collection {
    let id = format!("{ID}{url}");
    let title = v.pointer("/current/title").and_then(Value::as_str).unwrap_or_default().to_owned();
    let artist = v.get("artist").and_then(Value::as_str).unwrap_or_default().to_owned();
    let thumbs = v.get("art_id").and_then(Value::as_u64).map(art).unwrap_or_default();
    let tracks: Vec<Track> = v
        .get("trackinfo")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|t| audio_of(t).is_some())
        .filter_map(|t| {
            // A track's own page has no link to itself.
            let at = t.get("title_link").and_then(Value::as_str).map_or(Some(url.clone()), |link| url.join(link).ok())?;
            let by = t.get("artist").and_then(Value::as_str).filter(|a| !a.trim().is_empty()).unwrap_or(&artist);
            Some(Track {
                id: format!("{ID}{at}"),
                title: t.get("title")?.as_str()?.to_owned(),
                artists: vec![Link { name: by.to_owned(), id: None }],
                album: Some(Link { name: title.clone(), id: Some(id.clone()) }),
                duration: seconds(t.get("duration")),
                thumbs: thumbs.clone(),
                track_nr: t.get("track_num").and_then(Value::as_u64).and_then(|n| u16::try_from(n).ok()),
                ..Default::default()
            })
        })
        .collect();
    Collection {
        id,
        is_album: true,
        save_id: None,
        mix: None,
        subtitle: artist.clone(),
        artists: vec![Link { name: artist, id: None }],
        title,
        description: None,
        thumbs,
        album_credit_videos: vec![None; tracks.len()],
        count: Some(tracks.len() as u64),
        tracks,
        set_ids: Vec::new(),
        owned: false,
        sorts: Vec::new(),
        suggestions_token: None,
    }
}

/// A search's tracks (not its albums or artists), each told by its page.
fn tracks(v: &Value) -> Value {
    let found: Vec<Value> = v
        .pointer("/auto/results")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|r| r.get("type").and_then(Value::as_str) == Some("t"))
        .map(|r| json!({ "id": r.get("item_url_path"), "title": r.get("name"), "artist": r.get("band_name") }))
        .collect();
    json!({ "tracks": found })
}

/// What a release's or a track's page says of it (`data-tralbum`). The attribute's JSON
/// has its quotes written `&quot;`, so the first `"` after it is its end.
fn tralbum(page: &str) -> Option<Value> {
    const ATTR: &str = "data-tralbum=\"";
    let start = page.find(ATTR)? + ATTR.len();
    let end = start + page[start..].find('"')?;
    serde_json::from_str(&page[start..end].replace("&quot;", "\"").replace("&amp;", "&")).ok()
}

/// A length as Bandcamp's JSON gives it (seconds, with a fraction), in whole seconds.
fn seconds(d: Option<&Value>) -> Option<u32> {
    d.and_then(Value::as_f64).map(|d| d.round() as u32).filter(|&d| d > 0)
}

/// The MP3 a track's page plays.
fn audio(tralbum: &Value) -> Option<String> {
    audio_of(tralbum.pointer("/trackinfo/0")?)
}

/// The MP3 a page plays for one of its tracks.
fn audio_of(track: &Value) -> Option<String> {
    track.pointer("/file/mp3-128")?.as_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_is_whole_seconds_or_unknown() {
        assert_eq!(seconds(Some(&json!(184.6))), Some(185));
        assert_eq!(seconds(Some(&json!(9999.21))), Some(9999));
        assert_eq!((seconds(Some(&json!(0.0))), seconds(Some(&json!("3:04"))), seconds(None)), (None, None, None));
    }

    #[test]
    fn search_keeps_tracks_only() {
        let v = json!({ "auto": { "results": [
            { "type": "t", "name": "Clair de Lune (Debussy)", "band_name": "Brooklyn Duo", "item_url_path": "https://brooklynduo.bandcamp.com/track/clair-de-lune-debussy" },
            { "type": "a", "name": "Brooklyn Sessions 1", "band_name": "Brooklyn Duo", "item_url_path": "https://brooklynduo.bandcamp.com/album/brooklyn-sessions-1" },
        ] } });
        assert_eq!(tracks(&v), json!({ "tracks": [{ "id": "https://brooklynduo.bandcamp.com/track/clair-de-lune-debussy", "title": "Clair de Lune (Debussy)", "artist": "Brooklyn Duo" }] }));
        assert_eq!(tracks(&json!({})), json!({ "tracks": [] }));
    }

    #[test]
    fn audio_from_the_page() {
        let page = r#"<script data-tralbum="{&quot;trackinfo&quot;:[{&quot;title&quot;:&quot;A &amp; B&quot;,&quot;file&quot;:{&quot;mp3-128&quot;:&quot;https://t4.bcbits.com/stream/x/mp3-128/1?p=0&amp;ts=2&quot;}}]}" data-other="1"></script>"#;
        let audio = |page: &str| tralbum(page).as_ref().and_then(audio);
        assert_eq!(audio(page).as_deref(), Some("https://t4.bcbits.com/stream/x/mp3-128/1?p=0&ts=2"));
        // A track the page doesn't play.
        assert_eq!(audio(r#"<script data-tralbum="{&quot;trackinfo&quot;:[{&quot;file&quot;:null}]}">"#), None);
        assert_eq!(audio("<html></html>"), None);
        assert!(is(&Url::parse("https://bandcamp.com").unwrap()) && !is(&Url::parse("https://x.bandcamp.com").unwrap()));
    }

    #[test]
    fn an_album_of_the_tracks_it_plays() {
        let v = json!({ "current": { "title": "Punisher" }, "artist": "Phoebe Bridgers", "art_id": 7, "trackinfo": [
            { "title": "Kyoto", "title_link": "/track/kyoto", "track_num": 3, "duration": 184.6, "file": { "mp3-128": "https://t4.bcbits.com/a" } },
            { "title": "Not yet heard", "title_link": "/track/not-yet", "track_num": 4, "duration": 200.0, "file": null },
        ] });
        let c = collection(&Url::parse("https://phoebebridgers.bandcamp.com/album/punisher").unwrap(), &v);
        assert_eq!((c.id.as_str(), c.title.as_str(), c.subtitle.as_str(), c.tracks.len()), ("bc:https://phoebebridgers.bandcamp.com/album/punisher", "Punisher", "Phoebe Bridgers", 1));
        let t = &c.tracks[0];
        assert_eq!((t.id.as_str(), t.duration, t.track_nr, t.artist_line()), ("bc:https://phoebebridgers.bandcamp.com/track/kyoto", Some(185), Some(3), "Phoebe Bridgers".to_owned()));
        assert_eq!(page(&t.id), Some("https://phoebebridgers.bandcamp.com/track/kyoto"));
        assert_eq!(page("dQw4w9WgXcQ"), None);
    }

    #[test]
    fn search_finds_albums_tracks_and_artists() {
        let v = json!({ "auto": { "results": [
            { "type": "b", "name": "Beach House", "item_url_root": "https://beachhouse.bandcamp.com", "img": "https://f4.bcbits.com/img/0026683180_23.jpg" },
            { "type": "a", "name": "Bloom", "band_name": "Beach House", "art_id": 3016018801u64, "item_url_path": "https://beachhouse.bandcamp.com/album/bloom" },
            { "type": "t", "name": "Myth", "band_name": "Beach House", "art_id": 1, "item_url_path": "https://beachhouse.bandcamp.com/track/myth" },
            { "type": "f", "name": "a fan" },
        ] } });
        let found = hits(&v);
        assert_eq!(found.len(), 3);
        assert_eq!((&found[0].target, found[0].round), (&Target::Artist("bc:https://beachhouse.bandcamp.com".into()), true));
        assert_eq!(found[0].thumbs[0].url, "https://f4.bcbits.com/img/0026683180_10.jpg");
        assert_eq!(found[1].target, Target::Album("bc:https://beachhouse.bandcamp.com/album/bloom".into()));
        assert!(matches!(&found[2].target, Target::Song(t) if t.id == "bc:https://beachhouse.bandcamp.com/track/myth" && t.artist_line() == "Beach House"));
    }

    #[test]
    fn an_artists_releases_from_their_music_page() {
        let html = r#"<meta property="og:site_name" content="Beach House">
            <li data-item-id="album-1" class="music-grid-item square first-four"><a href="/album/april-suzanne"><div class="art"><img src="https://f4.bcbits.com/img/a1907663665_2.jpg" alt="" /></div>
            <p class="title">April Suzanne <br><span class="artist-override">Beach House &amp; Robert Lester Folsom</span></p></a></li>
            <li data-item-id="album-2" class="music-grid-item square"><a href="/album/7?from=x"><div class="art"><img class="lazy" src="/img/0.gif" data-original="https://f4.bcbits.com/img/a2_2.jpg" /></div><p class="title">
                7
            </p></a></li>"#;
        let cards = releases(&Url::parse("https://beachhouse.bandcamp.com").unwrap(), html);
        assert_eq!(cards.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["April Suzanne", "7"]);
        assert_eq!(cards[1].target, Target::Album("bc:https://beachhouse.bandcamp.com/album/7".into()));
        assert_eq!((cards[1].thumbs[1].url.as_str(), cards[0].subtitle.as_str()), ("https://f4.bcbits.com/img/a2_2.jpg", "Beach House"));
    }

    #[test]
    fn radio_shows_play_as_songs() {
        let v = json!({ "results": [{ "id": 1028, "title": "The Metal Show", "subtitle": "Assumption", "date": "18 Dec 2026 00:00:00 GMT", "image_id": 48961522 }] });
        let cards = shows(&v);
        assert_eq!(cards[0].subtitle, "Assumption • 18 Dec 2026");
        assert_eq!(cards[0].thumbs[0].url, "https://f4.bcbits.com/img/0048961522_2.jpg");
        let Target::Song(t) = &cards[0].target else { panic!() };
        assert_eq!((t.id.as_str(), show(&t.id)), ("bc:radio:1028", Some("1028")));
        assert!(is_id(&t.id) && !is_id("dQw4w9WgXcQ"));
    }

    #[test]
    fn home_cards_open_each_release_by_one_id() {
        let v = json!({ "results": [
            { "title": "Sampler", "bandName": "A Label", "albumArtist": null, "itemUrl": "https://label.bandcamp.com/album/sampler?from=discover_page", "primaryImage": { "imageId": 9 } },
            { "title": "No picture", "bandName": "X", "itemUrl": "https://x.bandcamp.com/album/y" },
        ] });
        let cards = cards(&v);
        assert_eq!(cards.len(), 1);
        assert_eq!((cards[0].subtitle.as_str(), &cards[0].target), ("A Label", &Target::Album("bc:https://label.bandcamp.com/album/sampler".into())));
        assert_eq!(cards[0].thumbs[1].url, "https://f4.bcbits.com/img/a9_10.jpg");
    }

    #[test]
    fn a_release_sold_only_as_sevens_says_so() {
        let release = |packages: Value| json!({ "title": "t", "bandName": "B", "itemUrl": "https://b.bandcamp.com/album/t", "primaryImage": { "imageId": 9 }, "packageInfo": packages });
        let v = json!({ "results": [
            release(json!([{ "format": "vinyl", "title": "Limited 7\" single" }, { "format": "cd", "title": "CD" }])),
            release(json!([{ "format": "vinyl", "title": "Winter Blue 12\" Vinyl" }])),
            release(json!([{ "format": "vinyl", "title": "2LP" }, { "format": "vinyl", "title": "7-inch" }])),
            release(json!([])),
        ] });
        let subtitles: Vec<String> = cards(&v).into_iter().map(|c| c.subtitle).collect();
        assert_eq!(subtitles, ["7″ • B", "B", "B", "B"]);
    }
}

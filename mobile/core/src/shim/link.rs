//! Links to YouTube Music and YouTube, shared to the app or pasted into its search, and
//! Listen together's. The desktop's `link.rs` reads the same ones, and more: themes and
//! other music services, which the phone apps leave out.

use crate::jam::normalize_code;
use crate::model::Target;

#[derive(Clone, Debug, PartialEq)]
pub enum Link {
    Song { id: String, list: Option<String> },
    Page(Target),
    /// Only YouTube Music knows what this address stands for (`ytm::resolve`).
    Resolve(String),
    Jam(String),
}

const SCHEMES: [&str; 2] = ["aeri", "ytm-rs"];
const JAM_PAGES: [&str; 2] = ["aerimusic.app/jam", "grapedjuice.github.io/ytm-rs/jam"];

fn is_id(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The page of a browse id.
pub fn page(id: &str) -> Option<Target> {
    if !is_id(id) {
        return None;
    }
    let owned = id.to_owned();
    match id {
        _ if id.starts_with("MPRE") => Some(Target::Album(owned)),
        _ if id.starts_with("UC") => Some(Target::Artist(owned)),
        _ if id.starts_with("MPSP") => Some(Target::Playlist(owned)),
        _ => id.strip_prefix("VL").map(|list| Target::Playlist(list.to_owned())),
    }
}

/// The first link in `text`.
pub fn parse(text: &str) -> Option<Link> {
    text.split_whitespace().find_map(parse_one)
}

fn param<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    query.split('&').find_map(|p| p.strip_prefix(name)?.strip_prefix('=')).filter(|v| !v.is_empty())
}

fn parse_one(word: &str) -> Option<Link> {
    let word = word.trim_matches(['<', '>', '(', ')', '"', '\'', ',', '.', '!', ';']);
    let (scheme, rest) = word.split_once("://").unwrap_or(("https", word));
    let rest = rest.split('#').next()?;
    let (address, query) = rest.split_once('?').unwrap_or((rest, ""));
    if SCHEMES.iter().any(|s| scheme.eq_ignore_ascii_case(s)) {
        let (host, path) = address.split_once('/').unwrap_or((address, ""));
        let code = Some(path.trim_matches('/')).filter(|c| !c.is_empty()).or(param(query, "c"));
        return code.filter(|_| host.eq_ignore_ascii_case("jam")).and_then(normalize_code).map(Link::Jam);
    }
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    if JAM_PAGES.iter().any(|p| address.trim_end_matches('/').eq_ignore_ascii_case(p)) {
        return param(query, "c").and_then(normalize_code).map(Link::Jam);
    }
    let (host, path) = address.split_once('/')?;
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").or(host.strip_prefix("m.")).unwrap_or(&host);
    let mut path = path.split('/');
    let (first, second) = (path.next()?, path.next().unwrap_or(""));
    let list = param(query, "list").filter(|id| is_id(id));
    match (host, first) {
        ("youtu.be", id) => song(id, list),
        ("youtube.com" | "music.youtube.com", "watch") if param(query, "v").is_some() => song(param(query, "v")?, list),
        ("youtube.com" | "music.youtube.com", "watch" | "playlist") => list.map(playlist),
        ("youtube.com" | "music.youtube.com", "shorts" | "live" | "embed") => song(second, None),
        ("youtube.com" | "music.youtube.com", "browse" | "channel") => page(second).map(Link::Page),
        ("youtube.com" | "music.youtube.com", handle) if handle.len() > 1 && handle.starts_with('@') => Some(Link::Resolve(format!("https://music.youtube.com/{handle}"))),
        _ => None,
    }
}

fn playlist(id: &str) -> Link {
    // An album's own list: only YouTube Music knows which album's.
    if id.starts_with("OLAK5uy_") {
        return Link::Resolve(format!("https://music.youtube.com/playlist?list={id}"));
    }
    Link::Page(Target::Playlist(id.strip_prefix("VL").unwrap_or(id).to_owned()))
}

fn song(id: &str, list: Option<&str>) -> Option<Link> {
    // Radios, mixes and Liked Music are whoever's copied the link.
    let list = list.filter(|l| ["PL", "OLAK5uy_", "RDCLAK5uy_"].iter().any(|kind| l.starts_with(kind)));
    (id.len() == 11 && is_id(id)).then(|| Link::Song { id: id.to_owned(), list: list.map(str::to_owned) })
}

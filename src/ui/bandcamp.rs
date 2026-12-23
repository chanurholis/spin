//! The Bandcamp side of the app, picked with the source switch by the account button
//! (`switch`). Its pages are Bandcamp's lists (`sources::bandcamp::List`) as grids of
//! cards: Home with a chip for each format, a search, an artist's releases and Bandcamp
//! Radio. Releases open on the album page and play from Bandcamp; what only YouTube Music
//! can do with a song (like, playlists, radio, downloads) isn't offered for Bandcamp's.

use std::collections::HashMap;

use egui::{Rect, RichText, Ui, pos2, vec2};

use super::widgets::{self, card, chip, named, pill};
use super::{Action, App, Page, arrive};
use crate::backend::Req;
use crate::model::{Target, Track};
use crate::sources::bandcamp::{Format, List, Listed};
use crate::theme::{self, icon};

const CARD: f32 = 180.0;
/// How long a list may take before the page offers to ask again (an error only toasts).
const STALE: f64 = 20.0;

/// The lists asked for, each as it's come back so far.
#[derive(Default)]
pub struct Lists {
    shown: HashMap<List, Shown>,
    /// The format Home shows.
    pub format: Format,
}

struct Shown {
    listed: Option<Listed>,
    /// When it (or its next cards) was last asked for, while that's on its way.
    asked: Option<f64>,
}

impl Lists {
    /// `list` as it's come back, asked for when it hasn't been.
    fn get(&mut self, app_backend: &crate::backend::Backend, list: &List, now: f64) -> &mut Shown {
        self.shown.entry(list.clone()).or_insert_with(|| {
            app_backend.request(Req::Bandcamp { list: list.clone(), next: None });
            Shown { listed: None, asked: Some(now) }
        })
    }

    /// `list`'s cards as far as they've come, asking for it when it hasn't been.
    pub(super) fn cards(&mut self, backend: &crate::backend::Backend, list: &List, now: f64) -> &[crate::model::Card] {
        self.listed(backend, list, now).unwrap_or_default()
    }

    /// `cards`, `None` while the list is on its way.
    pub(super) fn listed(&mut self, backend: &crate::backend::Backend, list: &List, now: f64) -> Option<&[crate::model::Card]> {
        self.get(backend, list, now).listed.as_ref().map(|l| l.cards.as_slice())
    }

    /// `Resp::Bandcamp`: a list, or the cards after the ones it had (`more`).
    pub fn arrived(&mut self, list: List, listed: Listed, more: bool) {
        let shown = self.shown.entry(list).or_insert(Shown { listed: None, asked: None });
        shown.asked = None;
        match (&mut shown.listed, more) {
            (Some(had), true) => {
                had.cards.extend(listed.cards);
                had.next = listed.next;
            }
            _ => shown.listed = Some(listed),
        }
    }

    /// Forget every list, so each is asked for again when next shown (the refresh button).
    pub fn refresh(&mut self) {
        self.shown.clear();
    }
}

/// Whether `id` (a song's, an album's or an artist's) is Bandcamp's.
pub(super) fn is(id: &str) -> bool {
    crate::sources::bandcamp::is_id(id)
}

/// The source switch, left of the account button: YouTube Music's play button, or
/// Bandcamp's mark, for the side being shown; a click goes to the other one's Home.
pub(super) fn switch(app: &mut App, ui: &mut Ui, r: Rect, resp: egui::Response) {
    let (now_on, other) = if app.bandcamp { ("Bandcamp", "YouTube Music") } else { ("YouTube Music", "Bandcamp") };
    let tip = crate::tr!("bandcamp-switch-to", source = other);
    let resp = named(resp, &tip).on_hover_text(format!("{now_on}\n{tip}")).on_hover_cursor(egui::CursorIcon::PointingHand);
    let h = theme::anim_bool(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.15);
    let p = ui.painter();
    p.circle_filled(r.center(), r.width() / 2.0, theme::glass(0.08 + 0.08 * h));
    let c = r.center();
    if app.bandcamp {
        // Bandcamp's mark: a slanted band, in its blue.
        let blue = egui::Color32::from_rgb(0x1d, 0xa0, 0xc3);
        let (w, hh) = (r.width() * 0.26, r.height() * 0.17);
        let pts = vec![pos2(c.x - w - hh * 0.6, c.y + hh), pos2(c.x - w + hh * 0.6, c.y - hh), pos2(c.x + w + hh * 0.6, c.y - hh), pos2(c.x + w - hh * 0.6, c.y + hh)];
        p.add(egui::Shape::convex_polygon(pts, blue, egui::Stroke::NONE));
    } else {
        // YouTube Music's: a play triangle in a red disc.
        let red = egui::Color32::from_rgb(0xff, 0x00, 0x33);
        let rr = r.width() * 0.3;
        p.circle_filled(c, rr, red);
        let t = rr * 0.45;
        p.add(egui::Shape::convex_polygon(vec![pos2(c.x - t * 0.7, c.y - t), pos2(c.x + t, c.y), pos2(c.x - t * 0.7, c.y + t)], egui::Color32::WHITE, egui::Stroke::NONE));
    }
    if resp.clicked() {
        set(app, !app.bandcamp);
    }
}

/// Show `bandcamp`'s side (or YouTube Music's), from its Home.
pub(super) fn set(app: &mut App, bandcamp: bool) {
    if app.bandcamp == bandcamp {
        return;
    }
    app.bandcamp = bandcamp;
    app.search_text.clear();
    app.suggestions = Default::default();
    app.go(Page::Home);
}

/// Bandcamp's Home: what sells most now, in the format picked by its chips.
pub(super) fn home(app: &mut App, ui: &mut Ui, now: f64) {
    super::pages::page_title(ui, "Bandcamp");
    ui.add_space(10.0);
    let g = arrive::group(ui, "bandcamp-formats");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        for (i, f) in Format::ALL.into_iter().enumerate() {
            if arrive::item(ui, g, i, 6.0, |ui| chip(ui, f.label(), app.bc.format == f)).clicked() {
                app.bc.format = f;
            }
        }
    });
    ui.add_space(14.0);
    grid(app, ui, &List::Discover(app.bc.format), now);
}

/// A search of Bandcamp: its albums, tracks and artists.
pub(super) fn search(app: &mut App, ui: &mut Ui, q: &str, now: f64) {
    super::pages::page_title(ui, &crate::tr!("bandcamp-results-for", query = q));
    ui.add_space(14.0);
    grid(app, ui, &List::Search(q.to_owned()), now);
}

/// An artist's (or label's) releases.
pub(super) fn artist(app: &mut App, ui: &mut Ui, id: &str, now: f64) {
    let list = List::Artist(id.to_owned());
    let name = app.bc.shown.get(&list).and_then(|s| s.listed.as_ref()).and_then(|l| l.title.clone());
    super::pages::page_title(ui, name.as_deref().unwrap_or(crate::tr!("ui-artist")));
    ui.add_space(14.0);
    grid(app, ui, &list, now);
}

/// Bandcamp Radio: its shows, newest first, each played as one long song.
pub(super) fn radio(app: &mut App, ui: &mut Ui, now: f64) {
    super::pages::page_title(ui, crate::tr!("bandcamp-radio"));
    ui.add_space(14.0);
    grid(app, ui, &List::Radio, now);
}

/// `list`'s cards, wrapped to the page's width, and a Show more while there are more.
fn grid(app: &mut App, ui: &mut Ui, list: &List, now: f64) {
    let backend = app.backend.clone();
    let shown = app.bc.get(&backend, list, now);
    let waiting = shown.asked.is_some_and(|at| now - at < STALE);
    let Some(listed) = &shown.listed else {
        if waiting {
            widgets::skeleton(ui, now, 2, CARD);
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        } else if pill(ui, crate::tr!("ui-try-again"), None, false).clicked() {
            shown.asked = Some(now);
            backend.request(Req::Bandcamp { list: list.clone(), next: None });
        }
        return;
    };
    if listed.cards.is_empty() {
        ui.add_space(20.0);
        ui.label(RichText::new(crate::tr!("nav-empty")).color(theme::text_dim()));
        return;
    }
    let (cards, next) = (listed.cards.clone(), listed.next.clone());
    let acts = &mut app.actions;
    let g = arrive::group(ui, ("bandcamp", list));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(20.0, 22.0);
        for (i, c) in cards.iter().enumerate() {
            arrive::item(ui, g, i, 16.0, |ui| card(ui, c, CARD, false, None, acts));
        }
    });
    if let Some(next) = next {
        ui.add_space(18.0);
        if waiting {
            widgets::loader(ui);
        } else if pill(ui, crate::tr!("bandcamp-show-more"), Some(icon::CHEVRON_DOWN), false).clicked() {
            app.bc.get(&backend, list, now).asked = Some(now);
            backend.request(Req::Bandcamp { list: list.clone(), next: Some(next) });
        }
    }
}

/// The label of what the search box finds on the side shown.
pub(super) fn search_hint(app: &App) -> Option<&'static str> {
    app.bandcamp.then(|| crate::tr!("bandcamp-search"))
}

/// Whether `a` is something only YouTube Music can do, asked of a Bandcamp song or release:
/// it's dropped (`App::apply`), wherever it was asked from, as its buttons aren't shown.
pub(super) fn youtube_only(a: &Action) -> bool {
    let target = |t: &Target| match t {
        Target::Song(t) => is(&t.id),
        Target::Album(id) | Target::Playlist(id) | Target::Artist(id) => is(id),
    };
    let any = |tracks: &[Track]| tracks.iter().any(|t| is(&t.id));
    match a {
        Action::Radio(t) | Action::Mix(t, _) | Action::SongInfo(t) | Action::Like(t, _) | Action::Dislike(t) | Action::RemoveLike(t) | Action::Download(t) | Action::DeleteUpload(t) => is(&t.id),
        Action::LikeHeard { video_id: id, .. } | Action::RemoveDislike(id) | Action::Hide(id, _) => is(id),
        Action::LikeMany(tracks, _) | Action::AddToPlaylist(tracks) | Action::NewPlaylist(tracks) => any(tracks),
        Action::Share(t) | Action::SpeedDial(t, _) | Action::SaveToLibrary(t, _) => target(t),
        Action::DownloadMany(t, _, tracks) => t.as_ref().is_some_and(target) || tracks.as_deref().is_some_and(any),
        _ => false,
    }
}

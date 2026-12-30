//! The core of the iOS and Android apps: the desktop's own modules (included from
//! `../../../src`, so a fix there reaches the phones), the few pieces around them a phone
//! does its own way (`shim`), and `api`, what Swift and Kotlin see through UniFFI.

// The desktop's modules have parts no phone uses.
#![allow(dead_code)]

uniffi::setup_scaffolding!();

#[macro_use]
#[path = "../../../src/i18n.rs"]
mod i18n;

#[path = "../../../src/innertube.rs"]
mod innertube;
#[path = "../../../src/jam.rs"]
mod jam;
#[path = "../../../src/jsc.rs"]
mod jsc;
#[path = "../../../src/listenbrainz.rs"]
mod listenbrainz;
#[path = "../../../src/locale.rs"]
mod locale;
#[path = "../../../src/lyrics.rs"]
mod lyrics;
#[path = "../../../src/lyrics_cache.rs"]
mod lyrics_cache;
#[path = "../../../src/model.rs"]
mod model;
#[path = "../../../src/scrobble_store.rs"]
mod scrobble_store;
#[path = "../../../src/sources.rs"]
mod sources;
#[path = "../../../src/webmusic.rs"]
mod webmusic;
#[path = "../../../src/ytm.rs"]
mod ytm;
#[path = "../../../src/ytmapi.rs"]
mod ytmapi;

mod recognize;
mod shim;
use shim::{backend, cache, link, proxy, transfer, turnstile, vault};

pub mod api;

/// Milliseconds since 1970, by the phone's clock.
fn unix_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn unix_secs() -> u64 {
    unix_ms() / 1000
}

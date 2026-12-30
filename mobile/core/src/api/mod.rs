//! What the apps call. Each call runs on the core's own threads, never on the one that
//! asked, and stops when the asker gives up on it (a Swift task or a coroutine canceled).

// Boxing a variant isn't something UniFFI can do for Swift and Kotlin; these are few and short-lived.
#![allow(clippy::large_enum_variant)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};

use crate::{i18n, innertube, jsc, listenbrainz, locale, lyrics, model, proxy, sources, vault, webmusic, ytmapi};

mod account;
mod browse;
mod deck;
mod downloads;
mod keep;
mod lyrics_view;
mod playback;
mod room;
mod types;

pub use account::*;
pub use browse::*;
pub use deck::*;
pub use downloads::*;
pub use keep::SavedQueue;
pub use lyrics_view::*;
pub use playback::*;
pub use room::*;
pub use types::*;

/// The parts of a phone the core can't reach itself.
#[uniffi::export(with_foreign)]
pub trait Platform: Send + Sync {
    /// Reads a secret from the Keychain or the Keystore.
    fn secret(&self, name: String) -> Option<Vec<u8>>;
    /// Saves one. False when it couldn't be.
    fn set_secret(&self, name: String, value: Vec<u8>) -> bool;
    fn delete_secret(&self, name: String);
    /// A line for the system's log.
    fn log(&self, warning: bool, line: String);
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct CoreConfig {
    /// Kept between runs, and left out of the phone's backups where they can hold a sign-in.
    pub data_dir: String,
    pub downloads_dir: String,
    /// The app's language, as the phone names it ("id-ID").
    pub language: String,
    /// The phone's country ("ID"), for charts and what's offered.
    pub country: String,
    /// The player can't play Opus in WebM (AVPlayer).
    pub aac_only: bool,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CoreError {
    #[error("offline")]
    Offline,
    /// It takes an account, or the one signed in was signed out.
    #[error("sign in")]
    SignInNeeded,
    /// The words are ready to show, in the app's language where it has them.
    #[error("{reason}")]
    Failed { reason: String },
}

impl CoreError {
    fn of(e: &anyhow::Error) -> Self {
        log::warn!("{e:#}");
        if e.downcast_ref::<ytmapi::ApiError>().is_some_and(|a| a.status == 401) || e.is::<ytmapi::NotSignedIn>() || e.is::<webmusic::Revoked>() || e.is::<playback::NeedsAccount>() {
            return Self::SignInNeeded;
        }
        if e.chain().any(|c| c.downcast_ref::<reqwest::Error>().is_some_and(|r| r.is_connect() || r.is_timeout())) {
            return Self::Offline;
        }
        Self::Failed { reason: e.to_string() }
    }
}

static RUNTIME: LazyLock<tokio::runtime::Runtime> = LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("spin-core").enable_all().build().expect("the core's threads")
});

struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn run<T: Send + 'static>(task: impl Future<Output = anyhow::Result<T>> + Send + 'static) -> Result<T, CoreError> {
    let task = RUNTIME.spawn(task);
    let _stop = AbortOnDrop(task.abort_handle());
    match task.await {
        Ok(answer) => answer.map_err(|e| CoreError::of(&e)),
        Err(e) => Err(CoreError::Failed { reason: e.to_string() }),
    }
}

/// What every call works with.
struct Shared {
    api: ytmapi::Api,
    solver: jsc::Solver,
    lyrics: lyrics::Client,
    data_dir: PathBuf,
    aac_only: bool,
    /// Premium's 256 kbps, for an account that has it.
    high_quality: AtomicBool,
    /// Whether the account has Premium, by the sign-in (`Api::epoch`) that was asked.
    premium: tokio::sync::Mutex<Option<(u64, bool)>>,
    listening: playback::Listening,
    downloads: downloads::Downloads,
    keep: keep::Keep,
}

impl Shared {
    fn signed_in(&self) -> bool {
        self.api.account().is_some()
    }
}

#[derive(uniffi::Object)]
pub struct SpinCore {
    shared: Arc<Shared>,
}

struct Logger(Arc<dyn Platform>);

impl log::Log for Logger {
    fn enabled(&self, m: &log::Metadata<'_>) -> bool {
        m.level() <= if m.target().starts_with("spin_core") { log::Level::Info } else { log::Level::Warn }
    }

    fn log(&self, r: &log::Record<'_>) {
        if self.enabled(r.metadata()) {
            self.0.log(r.level() <= log::Level::Warn, format!("{}: {}", r.target(), r.args()));
        }
    }

    fn flush(&self) {}
}

/// The language the desktop app has that's nearest to the phone's.
fn nearest_language(tag: &str) -> &'static str {
    let tag = tag.replace('_', "-");
    let primary = |l: &str| l.split('-').next().unwrap_or_default().to_ascii_lowercase();
    let offered = || i18n::LANGUAGES.iter().map(|l| l.locale);
    // "zh-Hant-TW" and the like: the script says which Chinese it is.
    let traditional = ["Hant", "-TW", "-HK", "-MO"].iter().any(|s| tag.contains(s));
    if primary(&tag) == "zh" {
        return if traditional { "zh-TW" } else { "zh-CN" };
    }
    offered().find(|l| l.eq_ignore_ascii_case(&tag)).or_else(|| offered().find(|l| primary(l) == primary(&tag))).unwrap_or("en-US")
}

#[uniffi::export]
impl SpinCore {
    /// Once per run: it reads the saved sign-in and sources.
    #[uniffi::constructor]
    pub fn new(config: CoreConfig, platform: Arc<dyn Platform>) -> Arc<Self> {
        if log::set_boxed_logger(Box::new(Logger(platform.clone()))).is_ok() {
            log::set_max_level(log::LevelFilter::Info);
        }
        vault::init(platform);
        i18n::init(Some(nearest_language(&config.language)));
        let data_dir = PathBuf::from(&config.data_dir);
        if let Err(e) = std::fs::create_dir_all(&data_dir) {
            log::warn!("{}: {e}", data_dir.display());
        }
        let api = ytmapi::Api::new(&data_dir);
        api.set_locale(locale::Locale::from_codes(None, Some(&config.country)));
        listenbrainz::init(&data_dir);
        sources::load(&data_dir);
        let shared = Shared {
            solver: jsc::Solver::new(&data_dir),
            lyrics: lyrics::Client::new(proxy::http(), &data_dir),
            aac_only: config.aac_only,
            high_quality: AtomicBool::new(true),
            premium: Default::default(),
            listening: Default::default(),
            downloads: downloads::Downloads::load(&data_dir, PathBuf::from(&config.downloads_dir)),
            keep: keep::Keep::load(&data_dir),
            api,
            data_dir,
        };
        Arc::new(Self { shared: Arc::new(shared) })
    }

    pub fn set_high_quality(&self, on: bool) {
        self.shared.high_quality.store(on, Ordering::Relaxed);
    }

    /// Leaves out explicit songs and what else YouTube finds mature.
    pub fn set_restricted(&self, on: bool) {
        self.shared.api.set_restricted(on);
    }

    /// The language and country titles, names and charts come in.
    pub fn set_content_locale(&self, language: String, country: String) {
        self.shared.api.set_locale(locale::Locale::from_codes(Some(&language), Some(&country)));
    }

    /// Whether songs are looked for on Bandcamp before YouTube.
    pub fn bandcamp_first(&self) -> bool {
        sources::enabled()
    }

    pub fn set_bandcamp_first(&self, on: bool) -> Result<(), CoreError> {
        let mut list = sources::current().to_vec();
        for s in list.iter_mut().filter(|s| s.id == "bandcamp") {
            s.enabled = on;
        }
        sources::save(&self.shared.data_dir, &list).map_err(|e| CoreError::of(&e))
    }
}

/// A code and the name to show for it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CodeName {
    pub code: String,
    pub name: String,
}

#[uniffi::export]
pub fn content_languages() -> Vec<CodeName> {
    locale::LANGUAGES.iter().map(|l| CodeName { code: l.0.to_owned(), name: locale::language_label(l) }).collect()
}

#[uniffi::export]
pub fn content_countries() -> Vec<CodeName> {
    locale::COUNTRIES.iter().map(|c| CodeName { code: c.0.to_owned(), name: c.1.to_owned() }).collect()
}

/// How a song is asked of the sources and the lyrics: by the desktop's own type.
fn plain(track: Track) -> model::Track {
    track.into()
}

fn refused(e: &anyhow::Error) -> Option<&innertube::Refused> {
    e.downcast_ref()
}

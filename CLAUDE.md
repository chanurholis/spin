# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Spin is a native YouTube Music desktop client in Rust: egui/eframe for the UI, rodio/Symphonia for audio. It is a personal fork of Aeri (`grapedjuice/ytm-rs`, once called ytm-rs); the crate, binary and many file names still use `ytm-rs`. Read `AGENTS.md` and `CONTRIBUTING.md` before changing anything.

Brand assets come from `~/Downloads/spin-brand-master`, red `#D7263D`. Every name people see says Spin, including release files (`spin-setup-…`), `spin.log` and the default downloads folder (`Music/Spin`; `DEFAULT_NAMES` in `downloads.rs` has the earlier ones, which are kept until the listener agrees to move). Internal ids stay so settings and sign-in survive: the `ytm-rs` crate, binary, package and data folder, keychain entries, `aeri://` and `ytm-rs://` links, the theme id `aeri`, the installer's AppId. Updates and release notes come from this repository (`chanurholis/spin`, `src/update.rs`; a test checks it against `repository` in `Cargo.toml`), while the lyrics cache, Listen together relay and theme marketplace are still Aeri's servers: when merging from upstream, keep both that way. Bandcamp is a built-in source in this fork (`src/sources/bandcamp.rs`): ids starting `bc:` are Bandcamp pages, not YouTube video ids. The source switch by the account button (`App::bandcamp`, `ui/bandcamp.rs`) shows Bandcamp's side, where YouTube-only actions on `bc:` ids are dropped (`bandcamp::youtube_only`); `ui/turntable.rs` is the turntable page, whose pitch is the app's speed setting.

## Commands

```sh
cargo build --release                               # app at target/release/ytm-rs
cargo run                                           # debug build (deps are still optimized, see [profile.dev.package."*"])
cargo test --locked                                 # required before a PR (CI runs it on Windows, Linux, macOS)
cargo test --locked <name>                          # one test, by name substring
cargo test --locked <name> -- --ignored --nocapture # tests kept out of CI: they need the network, a device or a sign-in, or write files
cargo clippy --locked --all-targets -- -D warnings  # required before a PR, warnings fail
sh macos/bundle.sh target/release/ytm-rs "$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)" target/release  # macOS .app
```

- Linux build packages are listed in `README.md` under "Building from source" (ALSA, GTK 3, WebKitGTK 4.1, xdo, D-Bus).
- A build alone is not a check: run the app and try the change (see below), and say what was tried in the PR.
- Last.fm is off unless `YTM_LASTFM_API_KEY` / `YTM_LASTFM_API_SECRET` are set at build time (`build.rs` masks them into the binary). Never commit a key; `target/` holds plain copies.
- `server/` (Listen together relay) and `lyrics-server/` (lyrics caching proxy) are separate Cloudflare Workers in Rust with their own `Cargo.toml`, not part of the app build. Run the relay with `npx wrangler dev --local` in `server/` and point the app at it with `YTM_JAM_SERVER=ws://127.0.0.1:8787`.
- `site/` is the static website (aerimusic.app), deployed by `.github/workflows/pages.yml`.

### Trying a change in the running app

`YTM_*` environment variables ("Dev hook" in the code, most in `ui/mod.rs` and `ui/dev.rs`) drive the app without a mouse or keyboard. This opens a page off-screen and silent, saves `turntable.png` after 8 s and quits:

```sh
YTM_DATA_DIR=/tmp/spin-dev YTM_BACKGROUND=1 YTM_MUTE=1 YTM_PAGE=turntable \
  YTM_SCRIPT_DIR=/tmp YTM_SCRIPT="8:s:turntable;10:q" cargo run
```

- Always set `YTM_DATA_DIR`: it gives the run its own settings, caches, keychain entries and single-instance socket. Without it the run uses the real profile, and if the app is already open it only brings that window up and exits.
- `YTM_BACKGROUND` also keeps test plays out of the account's history. For a run that downloads, set `YTM_MUSIC_DIR` too.
- `YTM_SMOKE="query"` (or `id:<videoId>,…`) plays a song, `YTM_SEARCH` only searches, `YTM_NOWPLAYING=1` opens the player, `YTM_THEME=<preset id>` tries a theme, `YTM_SIZE=WxH` sets the window size (with `YTM_BACKGROUND`). `YTM_SCRIPT`'s steps (clicks, drags, typing, keys, scrolling) are listed above `dev_script` in `ui/dev.rs`.
- Debug builds log to stderr, release builds to `spin.log` in the data folder; `YTM_LOG=<file>` picks a file, `RUST_LOG` the level.
- `YTM_SHOT=<file.png> cargo test --locked deck_png -- --ignored` draws the turntable without a window.

## Architecture

One flat crate (`src/main.rs` declares every module). Three threads/contexts talk through channels:

- **UI** (`src/ui/`, entry `ui/mod.rs`): all app state, playback logic and per-frame egui layout. Sends `backend::Req`, drains `backend::Resp` once per frame (`ui/responses.rs`). Many requests carry a `generation`/`load`/`round`/`epoch` number so stale answers can be dropped; keep that pattern when adding requests. Widgets don't change playback themselves: they queue an `Action` (`ui/mod.rs`), and `App::apply` (`ui/actions.rs`) carries it out, after a jam guest's actions are turned into requests to the host and YouTube-only ones on `bc:` ids are dropped. A new action that only YouTube can do belongs in `bandcamp::youtube_only`. Settings are string keys in eframe's storage (`app.ron`), read in `App::new` and written in `App::save_to`.
- **Backend** (`backend.rs`): a tokio runtime doing all network work. Also resolves playback: resolve stream → start progressive download (`stream.rs`, parallel seek-aware range buffer) → build decoder on a blocking thread → hand it to the audio engine.
- **Audio** (`audio.rs`, `audio/`): one thread owns the output device and rodio player; UI controls it via `AudioHandle`/`AudioCmd`, reads status lock-free via `AudioStatus`. EQ, tempo, limiter etc. live in `audio/`.

YouTube Music access:
- `ytmapi.rs` = InnerTube transport (WEB_REMIX client, auth headers, visitor data); `ytm.rs` = parsing those responses into `model.rs` types (home, search, albums, artists, library, edits).
- Stream resolution has tiers: `innertube.rs` (visionOS client, plain URLs, used by default) → `webmusic.rs` (signed-in web client, Premium/age-restricted; URL challenges solved by yt-dlp's EJS solver in embedded QuickJS, `jsc.rs`) → `ytdlp.rs` (last resort, uses Node via `node.rs`, downloaded on demand). `sources.rs` lets user-configured add-ons supply audio before YouTube.
- Sign-in (`login.rs`) and Turnstile (`turnstile.rs`) run in webview child processes: `main()` re-executes the binary with a flag. Sing's worker (`sing/worker.rs`) and the updater helper (`update.rs`) are also modes of the same binary, checked at the top of `main()`.

Other big pieces: `lyrics.rs` (multi-provider synced lyrics, parsed like Better Lyrics' parsers), `preset.rs` + `assets/themes/presets/<id>.json` (themes; no code may branch on a theme id, everything is a field), `theme.rs` (design tokens), `shader.rs` (animated cover background), `jam.rs` (listen together client), `downloads.rs`, `airplay/` and `chromecast.rs`, `recognize/` (song recognition), `transfer/` (Spotify import).

### Vendored patches

`vendor/epaint`, `vendor/souvlaki`, `vendor/winit` are patched forks wired in via `[patch.crates-io]`. Changes in them are marked with "ytm-rs" notes; `Cargo.toml` explains each one. Keep those notes when touching vendored code.

## Conventions

- User-visible text goes through `tr!("id")` / `tr!("id", name = value)` (macro in `i18n.rs`) with the id defined in `locales/en-US/*.ftl` (Fluent). A test fails if an id is used but not defined in en-US, defined but unused, or defined twice. Other locales fall back to English; see `TRANSLATING.md`.
- American English in UI text ("color", "center", "canceled").
- Comments say why, not what. Commits and comments describe this app without naming other apps or clients.
- PR and commit titles: user-facing change with the area first, e.g. `Song lists: a click no longer starts a drag`. One change per PR; fill in `.github/pull_request_template.md`. At most two open PRs per person.
- A new file under `src/` needs an area glob (or a `# hub:` line) in `.github/labeler.yml`; CI's "Area label coverage" job fails without one.
- The version is in both `Cargo.toml` and `installer/ytm-rs.iss`; the release build fails if they differ.
- Tests sit next to the code (`#[cfg(test)] mod tests`, plus `*_tests.rs` files); fixtures are in `src/testdata/` and `src/hls/testdata/`. A new parser or calculation should get a small test.
- Adding a dependency needs a reason in the PR; `Cargo.toml` comments say why each non-obvious one is there; follow that.

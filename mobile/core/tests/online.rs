//! The core against the real services, signed out. Kept out of a plain `cargo test`:
//! `cargo test --test online -- --ignored --nocapture`.

mod common;

use std::sync::{Arc, mpsc};
use std::time::Duration;

use spin_core::api::*;

#[tokio::test(flavor = "multi_thread")]
#[ignore = "asks YouTube Music"]
async fn pages_come_with_what_the_apps_draw() {
    let dir = tempfile::tempdir().unwrap();
    let core = common::core(dir.path(), true);
    let (home, explore, search, hints) = tokio::join!(core.home(None, false), core.explore(), core.search_overview("daft punk".into()), core.search_hints("daft".into()));
    let home = home.unwrap();
    println!("home: {} shelves, {} chips, more {}", home.shelves.len(), home.chips.len(), home.next.is_some());
    assert!(!home.shelves.is_empty());
    let explore = explore.unwrap();
    println!("explore: {} albums, {} moods", explore.new_albums.len(), explore.moods.iter().map(|m| m.moods.len()).sum::<usize>());
    assert!(!explore.new_albums.is_empty() && !explore.moods.is_empty());
    let found = search.unwrap();
    println!("search: top {:?}, {} songs, {} albums, {} artists", found.top.as_ref().map(|t| &t.title), found.songs.len(), found.albums.len(), found.artists.len());
    assert!(!found.songs.is_empty() && found.songs[0].artwork.small.is_some());
    assert!(!hints.unwrap().hints.is_empty());

    let artist = found.artists.iter().chain(&found.top).find_map(|t| if let TileTarget::Artist { id } = &t.target { Some(id.clone()) } else { None }).expect("an artist");
    let (artist, albums) = tokio::join!(core.artist(artist), core.search("daft punk discovery".into(), SearchKind::Albums, None));
    let artist = artist.unwrap();
    println!("artist: {}, {:?} subscribers, {} top songs, releases {:?}", artist.name, artist.subscribers, artist.top.len(), artist.releases.iter().map(|r| (&r.title, r.tiles.len(), r.more.is_some())).collect::<Vec<_>>());
    assert!(!artist.top.is_empty() && !artist.releases.is_empty());
    let TileTarget::Album { id } = albums.unwrap().tiles.into_iter().next().expect("an album").target else { panic!("not an album") };
    let album = core.album(id).await.unwrap();
    println!("album: {} ({}), {} songs", album.title, album.subtitle, album.rows.len());
    assert!(album.rows.len() > 3 && album.rows.iter().all(|r| r.track.duration.is_some()));
    let radio = core.radio(found.songs[0].id.clone(), None).await.unwrap();
    assert!(radio.len() > 5, "{} songs on the radio", radio.len());
}

/// Fetches the first bytes of a stream as a player would, and names the file by them.
async fn opens(s: &AudioStream) -> &'static str {
    let http = reqwest::Client::builder().user_agent(s.user_agent.clone().unwrap_or("Spin".into())).build().unwrap();
    let bytes = http.get(&s.url).header("Range", "bytes=0-4095").send().await.unwrap().error_for_status().unwrap().bytes().await.unwrap();
    match &bytes[..] {
        [_, _, _, _, b'f', b't', b'y', b'p', ..] => "mp4",
        [0x1a, 0x45, 0xdf, 0xa3, ..] => "webm",
        [b'#', b'E', b'X', b'T', ..] => "hls",
        [b'I', b'D', b'3', ..] | [0xff, ..] => "mp3",
        _ => "?",
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "asks YouTube and Bandcamp"]
async fn songs_resolve_to_what_the_player_takes() {
    let dir = tempfile::tempdir().unwrap();
    let phone = common::core(dir.path(), true);
    phone.set_bandcamp_first(false).unwrap();
    let song = phone.search_overview("daft punk one more time".into()).await.unwrap().songs.remove(0);
    let first = phone.resolve(song.clone(), vec![]).await.unwrap();
    println!("{}: {:?} {:?} {} {:?} kbps {:?} ms {:?} dB: {}", song.title, first.origin, first.kind, first.codec, first.kbps, first.duration_ms, first.loudness_db, opens(&first).await);
    assert_eq!(first.codec, "AAC");
    let next = phone.resolve(song.clone(), vec![first.origin]).await.unwrap();
    println!("without it: {:?} {:?} {}: {}", next.origin, next.kind, next.codec, opens(&next).await);
    assert_ne!(next.origin, first.origin);

    let lyrics = phone.lyrics(song.clone()).await.unwrap();
    println!("lyrics: {:?}", lyrics.as_ref().map(|l| (l.timing, &l.source, l.lines.len(), &l.lines[0])));

    let records = phone.bandcamp(BandcampList::Discover { format: BandcampFormat::Vinyl }, None).await.unwrap();
    println!("bandcamp: {} records, more {}", records.tiles.len(), records.next.is_some());
    let TileTarget::Album { id } = records.tiles[0].target.clone() else { panic!("not an album") };
    let album = phone.album(id).await.unwrap();
    let track = album.rows[0].track.clone();
    assert!(is_bandcamp(track.id.clone()));
    let s = phone.resolve(track.clone(), vec![]).await.unwrap();
    println!("{} from Bandcamp: {} {:?} kbps: {}", track.title, s.codec, s.kbps, opens(&s).await);
}

struct Told(mpsc::Sender<Option<Download>>);

impl DownloadListener for Told {
    fn changed(&self, d: Download) {
        let _ = self.0.send(Some(d));
    }

    fn idle(&self) {
        let _ = self.0.send(None);
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "downloads a song"]
async fn a_song_is_saved_and_plays_offline() {
    let dir = tempfile::tempdir().unwrap();
    let phone = common::core(dir.path(), false);
    phone.set_bandcamp_first(false).unwrap();
    let song = phone.search_overview("daft punk one more time".into()).await.unwrap().songs.remove(0);
    let (tx, rx) = mpsc::channel();
    phone.set_download_listener(Some(Arc::new(Told(tx))));
    let started = std::time::Instant::now();
    phone.download(vec![song.clone(), song.clone()]);
    let mut last = None;
    while let Some(d) = rx.recv_timeout(Duration::from_secs(60)).expect("it moves along") {
        last = Some(d);
    }
    let last = last.unwrap();
    println!("{:?} {} bytes in {:?} {:?}", last.state, last.size, started.elapsed(), last.reason);
    assert_eq!(last.state, DownloadState::Done);
    assert!(last.size > 1_000_000 && last.track.artwork.large.as_deref().unwrap().starts_with("file://"));
    assert_eq!(phone.downloads().len(), 1);
    let s = phone.resolve(song.clone(), vec![]).await.unwrap();
    assert_eq!((s.kind, std::fs::metadata(&s.url).unwrap().len()), (StreamKind::Local, last.size));
    phone.remove_download(song.id.clone());
    assert!(!phone.is_downloaded(song.id) && std::fs::read_dir(dir.path().join("downloads")).unwrap().next().is_none());
}

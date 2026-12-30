//! What the core does without a network.

mod common;

use std::net::SocketAddr;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use spin_core::api::*;
use tokio_tungstenite::tungstenite::Message;

fn track(id: &str, title: &str) -> Track {
    let artists = vec![NamedLink { name: "Mira Solano".into(), id: None }];
    let artwork = Artwork { small: Some("https://i.ytimg.com/a.jpg".into()), medium: None, large: None, boxed: false };
    Track { id: id.into(), title: title.into(), artist_line: "Mira Solano".into(), artists, album: None, duration: Some(200), artwork, number: None, plays: None, video: false, explicit: false, stands_for: None }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// On every deck the apps lay out, the platter, the keys and the fader have room, and the
/// stylus set down somewhere on a record is read as being there.
#[test]
fn the_arm_reads_where_it_is_put() {
    // Width, height and layout of the deck in the mockup's phones and tablets.
    for (w, h, upright) in [(361.0, 460.0, true), (328.0, 320.0, true), (420.0, 289.0, false), (560.0, 540.0, true), (527.0, 541.0, false), (329.0, 500.0, false), (640.0, 676.0, false), (520.0, 780.0, false)] {
        let l = deck_layout(w, h, upright);
        assert!(l.width <= w + 0.01 && l.height <= h + 0.01, "{l:?}");
        assert!(l.platter_x - l.platter_radius >= 0.0 && l.platter_y - l.platter_radius >= 0.0, "{l:?}");
        assert!(l.pivot_x + l.platter_radius * 0.15 <= l.width, "the arm's base is on the deck: {l:?}");
        let under = if upright { l.fader_y0 } else { l.keys_y - 22.0 };
        assert!(l.platter_y + l.platter_radius <= under, "the platter clears the controls: {l:?}");
        if !upright {
            let (over, below) = (l.platter_y - l.platter_radius, under - l.platter_y - l.platter_radius);
            assert!(close(over, below) && below >= 13.9, "the platter is in the middle, off the keys: {l:?}");
            assert!(l.platter_x + l.platter_radius <= l.fader_x0 - 26.0, "and off the fader: {l:?}");
            assert!(l.height * 0.05 + 266.0 <= l.fader_x0 - 12.0, "the keys end before the fader: {l:?}");
        }
        for seven in [false, true] {
            for place in [0.0, 0.25, 0.5, 1.0] {
                let angle = arm_angle(l, seven, place);
                assert!(angle > arm_rest(), "the arm swings in from its rest");
                assert!(close(stylus_place(l, seven, angle).unwrap(), place), "{place} on {l:?}");
                assert!(close(arm_reach(l, seven, angle), angle));
            }
            assert!(arm_angle(l, seven, 0.0) < arm_angle(l, seven, 1.0));
            assert_eq!(stylus_place(l, seven, arm_rest()), None, "at rest it's off the record");
        }
    }
}

#[test]
fn a_record_is_shared_out_by_its_songs() {
    let songs = vec![Some(100), Some(300), None];
    // The third is taken for 200, the others' mean.
    assert_eq!(record_spot(songs.clone(), 0.0), RecordSpot { song: 0, within: 0.0 });
    let spot = record_spot(songs.clone(), 0.5);
    assert_eq!(spot.song, 1);
    assert!(close(spot.within, 200.0 / 300.0));
    assert!(close(record_place(songs.clone(), spot), 0.5));
    assert_eq!(record_spot(songs.clone(), 1.0), RecordSpot { song: 2, within: 1.0 });
    let gaps = record_gaps(songs);
    assert!(gaps.len() == 2 && close(gaps[0], 1.0 / 6.0) && close(gaps[1], 4.0 / 6.0));
    // An empty record has nowhere to be, and doesn't fall over.
    assert_eq!(record_spot(vec![], 0.4), RecordSpot { song: 0, within: 0.0 });
    assert_eq!(record_place(vec![], RecordSpot { song: 0, within: 0.0 }), 0.0);
}

#[test]
fn records_play_at_their_own_speed() {
    assert!(close(record_speed(false, false, 0.0), 1.0));
    assert!(close(record_speed(true, true, 0.0), 1.0));
    assert!(close(record_speed(false, true, 0.0), 1.35));
    assert!(close(record_speed(true, false, 0.0), 0.7407));
    assert!(close(record_speed(false, false, 0.08), 1.08));
    assert!(close(fader_pitch(1.0), 0.08) && close(fader_pitch(0.0), -0.08));
    assert_eq!(fader_pitch(0.52), 0.0, "it rests in the middle");
    assert!(close(fader_along(fader_pitch(0.8)), 0.8));
}

#[test]
fn a_sign_in_is_known_by_its_page_and_cookie() {
    assert!(sign_in_url().starts_with("https://accounts.google.com/"));
    assert!(is_signed_in_page("https://music.youtube.com/?cbrd=1".into()));
    for other in ["https://accounts.google.com/x?continue=https://music.youtube.com/", "http://music.youtube.com/", "https://music.youtube.com.evil.example/", "nonsense"] {
        assert!(!is_signed_in_page(other.into()), "{other}");
    }
    assert!(has_session("PREF=1; SAPISID=abc/def; SID=x".into()));
    assert!(!has_session("PREF=1; XSAPISID=abc; SAPISID=".into()));
}

#[test]
fn the_collection_and_history_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let record = Tile {
        title: "Slow Weather".into(),
        subtitle: "EP • 2026".into(),
        artwork: Artwork { small: None, medium: Some("https://example.com/a.jpg".into()), large: None, boxed: false },
        round: false,
        seven_inch: true,
        target: TileTarget::Album { id: "MPREb_1".into() },
    };
    {
        let core = common::core(dir.path(), false);
        assert!(!core.is_signed_in());
        assert!(core.toggle_collection(record.clone()));
        core.play_started(track("aaaaaaaaaaa", "First"), 0.0);
        core.play_started(track("bbbbbbbbbbb", "Second"), 12.0);
        core.play_started(track("aaaaaaaaaaa", "First"), 200.0);
        core.play_progress(120.0);
        core.play_ended(120.0);
        core.save_queue(SavedQueue { songs: vec![track("aaaaaaaaaaa", "First"), track("bbbbbbbbbbb", "Second")], index: 1, position: 31.5 });
    }
    let core = common::core(dir.path(), false);
    let queue = core.saved_queue().unwrap();
    assert_eq!((queue.songs[1].title.as_str(), queue.index, queue.position), ("Second", 1, 31.5));
    core.save_queue(SavedQueue { songs: vec![], ..queue });
    assert_eq!(core.saved_queue(), None);
    let kept = core.collection();
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].title.as_str(), kept[0].seven_inch, &kept[0].target), ("Slow Weather", true, &record.target));
    assert_eq!(kept[0].artwork.medium.as_deref(), Some("https://example.com/a.jpg"));
    assert!(core.in_collection(record.target.clone()));
    assert_eq!(core.local_history().iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["First", "Second"]);
    assert!(!core.toggle_collection(record));
    assert!(core.collection().is_empty());
    core.clear_local_history();
    assert!(core.local_history().is_empty());
}

#[test]
fn room_codes_are_read_as_typed() {
    let code = new_room_code();
    assert_eq!(room_code(format!(" {}-{} ", code[..3].to_lowercase(), &code[3..])), Some(code.clone()));
    assert_eq!(room_code("hello there".into()), None);
    assert!(room_link(code.clone()).ends_with(&code));
}

#[tokio::test]
async fn links_that_need_no_network_open() {
    let dir = tempfile::tempdir().unwrap();
    let core = common::core(dir.path(), false);
    for (text, to) in [
        ("https://music.youtube.com/playlist?list=PLabc_123", Some(Destination::Playlist { id: "PLabc_123".into() })),
        ("look: https://music.youtube.com/browse/MPREb_abc!", Some(Destination::Album { id: "MPREb_abc".into() })),
        ("https://www.youtube.com/channel/UCabc", Some(Destination::Artist { id: "UCabc".into() })),
        ("aeri://jam/ABC234", Some(Destination::Room { code: "ABC234".into() })),
        ("ytm-rs://jam/abc234/", Some(Destination::Room { code: "ABC234".into() })),
        ("https://aerimusic.app/jam/?c=ABC234", Some(Destination::Room { code: "ABC234".into() })),
        ("abc-234", Some(Destination::Room { code: "ABC234".into() })),
        ("https://example.com/watch?v=abcdefghijk", None),
        ("javascript://jam/ABC234", None),
        ("two words", None),
    ] {
        assert_eq!(core.open_link(text.into()).await.unwrap(), to, "{text}");
    }
}

struct Told(mpsc::Sender<RoomEvent>);

impl RoomListener for Told {
    fn happened(&self, event: RoomEvent) {
        let _ = self.0.send(event);
    }
}

/// A relay for one member at a time: what the member sends comes out of `heard`, and what
/// goes into `say` is said to it.
async fn relay(say: tokio::sync::mpsc::UnboundedReceiver<serde_json::Value>, heard: mpsc::Sender<serde_json::Value>) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut say = say;
        let (tcp, _) = listener.accept().await.unwrap();
        let (mut tx, mut rx) = tokio_tungstenite::accept_async(tcp).await.unwrap().split();
        loop {
            tokio::select! {
                m = say.recv() => match m {
                    Some(v) => tx.send(Message::text(v.to_string())).await.unwrap(),
                    None => return,
                },
                m = rx.next() => match m {
                    Some(Ok(Message::Text(t))) => { let _ = heard.send(serde_json::from_str(&t).unwrap()); }
                    Some(Ok(_)) => {}
                    _ => return,
                },
            }
        }
    });
    addr
}

fn next_of(rx: &mpsc::Receiver<serde_json::Value>, kind: &str) -> serde_json::Value {
    loop {
        let v = rx.recv_timeout(Duration::from_secs(5)).unwrap_or_else(|_| panic!("no {kind}"));
        if v["t"] == kind {
            return v;
        }
    }
}

/// A host and a guest, each with a relay played by the test: what the apps send is what
/// the desktop app reads, and the other way round.
#[tokio::test(flavor = "multi_thread")]
async fn a_room_from_both_sides() {
    let wait = Duration::from_secs(5);
    let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    let welcome = |you: &str| serde_json::json!({ "t": "welcome", "you": you, "host": "h", "control": false, "queue": true, "members": [{ "id": "h", "name": "Ana" }], "state": null, "tick": null, "now": now() });

    let (say, said) = tokio::sync::mpsc::unbounded_channel();
    let (heard_tx, heard) = mpsc::channel();
    let addr = relay(said, heard_tx).await;
    // Before any room is made: the only test here that reads it.
    unsafe { std::env::set_var("YTM_JAM_SERVER", format!("ws://{addr}")) };
    let (told, events) = mpsc::channel();
    let host = Room::new("ABC234".into(), true, "Ana".into(), Arc::new(Told(told)));
    say.send(welcome("h")).unwrap();
    assert!(matches!(events.recv_timeout(wait).unwrap(), RoomEvent::Joined { you, .. } if you == "h"));

    host.allow(true, true, false, Some(1));
    let control = next_of(&heard, "control");
    assert_eq!((&control["on"], &control["queue"]), (&true.into(), &true.into()));
    let row = |id: &str, title: &str| RoomRow { track: track(id, title), entry: None, owner: None, added_by: None };
    // The Bandcamp song isn't shared, and the index counts without it.
    let rows = vec![row("bc:https://a.bandcamp.com/track/x", "Hidden"), row("aaaaaaaaaaa", "First"), row("bbbbbbbbbbb", "Second")];
    host.publish(rows.clone(), 1, 4000, true);
    let state = next_of(&heard, "state");
    assert_eq!((state["index"].as_u64(), state["vid"].as_str(), state["pos"].as_u64(), state["queue"].as_array().unwrap().len()), (Some(0), Some("aaaaaaaaaaa"), Some(4000), 2));
    assert_eq!(state["guest_waiting"], 1);
    // Nothing guests would notice, then a seek.
    host.publish(rows.clone(), 1, 4100, true);
    host.publish(rows.clone(), 1, 60_000, true);
    assert_eq!(next_of(&heard, "tick")["pos"], 60_000);

    // A guest's requests: a jump is to the host's own row, and one song may wait.
    let ask = |cmd: serde_json::Value| say.send(serde_json::json!({ "t": "req", "from": "g", "name": "Budi", "cmd": cmd })).unwrap();
    ask(serde_json::json!({ "k": "jump", "index": 1 }));
    assert!(matches!(events.recv_timeout(wait).unwrap(), RoomEvent::Asked { ask: RoomAsk::Jump { row: 2 }, .. }));
    let song = serde_json::json!({ "id": "ccccccccccc", "title": "Third", "artists": [], "album": null, "duration": 10, "thumbs": [], "track_nr": null, "plays": null });
    ask(serde_json::json!({ "k": "add", "track": song }));
    let RoomEvent::Asked { row: added, .. } = events.recv_timeout(wait).unwrap() else { panic!("not asked") };
    assert_eq!((added.track.title.as_str(), added.owner.as_deref(), added.added_by.as_deref()), ("Third", Some("g"), Some("Budi")));
    let mut rows = rows;
    rows.push(added);
    host.publish(rows, 1, 61_000, true);
    let state = next_of(&heard, "state");
    assert_eq!((state["by"]["ccccccccccc"].as_str(), state["entries"][2]["owner"].as_str()), (Some("Budi"), Some("g")));
    ask(serde_json::json!({ "k": "add", "track": song }));
    ask(serde_json::json!({ "k": "skip" }));
    assert!(matches!(events.recv_timeout(wait).unwrap(), RoomEvent::Asked { ask: RoomAsk::Skip, .. }), "the second song was over the cap");
    host.leave(true);
    next_of(&heard, "end");

    // The guest's side, given what the host sent.
    let (say, said) = tokio::sync::mpsc::unbounded_channel();
    let (heard_tx, heard) = mpsc::channel();
    let addr = relay(said, heard_tx).await;
    unsafe { std::env::set_var("YTM_JAM_SERVER", format!("ws://{addr}")) };
    let (told, events) = mpsc::channel();
    let guest = Room::new("ABC234".into(), false, "Budi".into(), Arc::new(Told(told)));
    say.send(welcome("g")).unwrap();
    assert!(matches!(events.recv_timeout(wait).unwrap(), RoomEvent::Joined { you, .. } if you == "g"));
    let mut sent = state.clone();
    sent["ts"] = now().into();
    say.send(sent).unwrap();
    let RoomEvent::Queue { rows, index, playback, .. } = events.recv_timeout(wait).unwrap() else { panic!("no queue") };
    assert_eq!((rows.len(), index, playback.song.as_str(), playback.playing), (3, 0, "aaaaaaaaaaa", true));
    assert!((61_000..64_000).contains(&playback.position_ms), "{}", playback.position_ms);
    assert_eq!(rows[2].added_by.as_deref(), Some("Budi"));
    guest.ask(RoomAsk::PlayNext { track: track("ddddddddddd", "Fourth") });
    let req = next_of(&heard, "req");
    assert_eq!((req["cmd"]["k"].as_str(), req["cmd"]["track"]["title"].as_str()), (Some("next"), Some("Fourth")));
    say.send(serde_json::json!({ "t": "ended" })).unwrap();
    assert!(matches!(events.recv_timeout(wait).unwrap(), RoomEvent::Closed { .. }));
}

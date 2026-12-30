import SwiftUI

/// The turntable: the record on it, and where its switches and arm are.
@MainActor
@Observable
final class Turntable {
    /// Starts the `Playback.source` of what the turntable plays.
    static let source = "deck:"

    @ObservationIgnored private unowned let model: Model
    private(set) var record: Tile?
    private(set) var songs: [Track] = []
    private(set) var motor = false
    /// The stylus is on the record.
    private(set) var down = false
    /// 45 RPM, not 33⅓.
    private(set) var fast = false
    private(set) var pitch: Float = 0
    /// Where the stylus was set down or lifted, from 0 at the edge to 1 at the end.
    private var cue: Float = 0
    @ObservationIgnored private var loading: Task<Void, Never>?
    /// Whether the player played this record, and played at all, when it was last looked at.
    @ObservationIgnored private var seen = [false, false]

    init(_ model: Model) { self.model = model }

    var sevenInch: Bool { record?.sevenInch == true }
    var durations: [UInt32?] { songs.map(\.duration) }

    private var source: String? {
        guard case .album(let id) = record?.target else { return nil }
        return Self.source + id
    }

    /// The player plays this record.
    private var on: Bool { source != nil && model.playback.source == source }

    /// Paused or started from the lock screen, or something else was played.
    func playbackChanged() {
        let now = [on, model.playback.playing]
        guard now != seen else { return }
        seen = now
        if !on {
            motor = false
            down = false
        } else if model.playback.playing {
            motor = true
            down = true
        } else if motor, down {
            cue = place
            down = false
        }
        turn()
    }

    /// Where the stylus is over the record.
    var place: Float {
        let playback = model.playback!
        guard on, down, playback.duration > 0, let song = songs.firstIndex(where: { $0.id == playback.current?.id }) else { return cue }
        let within = Float(min(max(playback.position / playback.duration, 0), 1))
        return recordPlace(durations: durations, spot: RecordSpot(song: UInt32(song), within: within))
    }

    /// Puts a record on, and plays it from the start.
    func putOn(_ tile: Tile) {
        guard case .album(let id) = tile.target else { return }
        loading?.cancel()
        loading = Task {
            do {
                let list = try await model.core.album(id: id)
                if Task.isCancelled { return }
                record = tile
                songs = list.rows.map(\.track)
                fast = tile.sevenInch
                motor = true
                lower(at: 0)
            } catch {
                model.say(error)
            }
        }
    }

    func startStop() {
        if motor {
            // The arm stays down on a record that stops.
            cue = place
            motor = false
            if on { model.playback.play(false) }
        } else {
            motor = true
            if down { lower(at: cue) }
        }
    }

    func liftOrLower() { down ? lift() : lower(at: cue) }

    func lift() {
        cue = place
        down = false
        if on { model.playback.play(false) }
    }

    /// Sets the stylus down: what's there plays, if the platter turns.
    func lower(at place: Float) {
        cue = place
        down = true
        guard motor, !songs.isEmpty else { return }
        let spot = recordSpot(durations: durations, place: place)
        let song = Int(spot.song)
        let from = Double(songs[song].duration ?? 0) * Double(spot.within)
        let playback = model.playback!
        if on, playback.current?.id == songs[song].id {
            playback.seek(to: from)
            playback.play(true)
        } else {
            playback.playAll(songs, at: song, source: source, position: from)
        }
        turn()
    }

    func turn(fast: Bool) {
        self.fast = fast
        turn()
    }

    func set(pitch: Float) {
        self.pitch = pitch
        turn()
    }

    private func turn() {
        model.playback.turn(at: on ? recordSpeed(sevenInch: sevenInch, rpm45: fast, pitch: pitch) : nil)
    }
}

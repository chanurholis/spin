import AVFoundation
import OSLog
import SwiftUI

enum Repeat: CaseIterable { case off, all, one }

struct QueueRow: Identifiable, Equatable {
    let id: Int
    let track: Track
    /// Added by autoplay, which only fills the end.
    var auto = false
    /// In a session: the row's own name, who can move it and who asked for it.
    var entry: String?
    var owner: String?
    var addedBy: String?
}

/// The queue and the player.
@MainActor
@Observable
final class Playback {
    @ObservationIgnored private unowned let model: Model
    @ObservationIgnored private let logger = Logger(subsystem: "io.github.chanurholis.spin", category: "player")

    private(set) var rows: [QueueRow] = []
    private(set) var index = -1
    /// What the listener wants: true also while a song still loads.
    private(set) var playing = false
    private(set) var loading = false
    private(set) var stream: AudioStream?
    private(set) var repeats = Repeat.off
    private(set) var shuffled = false
    private(set) var speed: Float = 1
    /// What the queue was started from: a list's id, or a record on the turntable.
    private(set) var source: String?
    private(set) var sleepAt: Date?
    private(set) var sleepAfterSong = false

    /// The order before shuffling, by the rows' ids.
    @ObservationIgnored private var ordered: [Int] = []
    @ObservationIgnored private var recordSpeed: Float?
    @ObservationIgnored private var lastId = 0
    @ObservationIgnored private var loadTask: Task<Void, Never>?
    @ObservationIgnored private var aheadTask: Task<Void, Never>?
    /// The next song, once the player holds it too.
    @ObservationIgnored private var ahead: (row: Int, stream: AudioStream, item: AVPlayerItem)?
    @ObservationIgnored private var item: AVPlayerItem?
    /// Where the song on didn't play from.
    @ObservationIgnored private var tried: [StreamOrigin] = []
    @ObservationIgnored private var failures = 0
    /// Where a song that's still loading will start.
    @ObservationIgnored private var start: Double = 0
    @ObservationIgnored private var askedAt = ContinuousClock.now
    @ObservationIgnored private var heard = 0
    /// Whether `playStarted` was called for the song on.
    @ObservationIgnored private var counted = false
    /// Where the song before it was left.
    @ObservationIgnored private var leftAt: Double = 0
    @ObservationIgnored private let player = AVQueuePlayer()
    @ObservationIgnored private var watches: [NSKeyValueObservation] = []
    @ObservationIgnored private var itemWatch: NSKeyValueObservation?
    @ObservationIgnored private var screen: LockScreen!
    /// Set when a call stopped the music, which goes on after it.
    @ObservationIgnored private var interrupted = false

    var current: Track? { rows.indices.contains(index) ? rows[index].track : nil }
    var currentId: Int? { rows.indices.contains(index) ? rows[index].id : nil }

    init(_ model: Model) {
        self.model = model
        try? AVAudioSession.sharedInstance().setCategory(.playback, mode: .default, policy: .longFormAudio)
        // A song that ends stays, to be played again; one with another ready goes on to it.
        player.actionAtItemEnd = .pause
        screen = LockScreen(model)
        watches = [
            player.observe(\.currentItem) { [weak self] _, _ in
                Task { @MainActor in self?.itemChanged() }
            },
            player.observe(\.timeControlStatus) { [weak self] _, _ in
                Task { @MainActor in self?.statusChanged() }
            },
        ]
        let center = NotificationCenter.default
        center.addObserver(forName: .AVPlayerItemDidPlayToEndTime, object: nil, queue: .main) { [weak self] note in
            let ended = note.object as? AVPlayerItem
            MainActor.assumeIsolated {
                guard let self, ended === self.item, self.ahead == nil, !self.loading else { return }
                self.onEnded()
            }
        }
        center.addObserver(forName: .AVPlayerItemFailedToPlayToEndTime, object: nil, queue: .main) { [weak self] note in
            let failed = note.object as? AVPlayerItem
            MainActor.assumeIsolated {
                guard let self, failed === self.item else { return }
                self.onFailed()
            }
        }
        center.addObserver(forName: AVAudioSession.interruptionNotification, object: nil, queue: .main) { [weak self] note in
            let type = (note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt).flatMap(AVAudioSession.InterruptionType.init(rawValue:))
            let options = (note.userInfo?[AVAudioSessionInterruptionOptionKey] as? UInt).map(AVAudioSession.InterruptionOptions.init(rawValue:))
            MainActor.assumeIsolated { self?.interruption(type, options ?? []) }
        }
        center.addObserver(forName: AVAudioSession.routeChangeNotification, object: nil, queue: .main) { [weak self] note in
            let reason = (note.userInfo?[AVAudioSessionRouteChangeReasonKey] as? UInt).flatMap(AVAudioSession.RouteChangeReason.init(rawValue:))
            // The headphones came out.
            MainActor.assumeIsolated { if reason == .oldDeviceUnavailable, self?.playing == true { self?.play(false) } }
        }
        Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(1))
                self?.tick()
            }
        }
    }

    // MARK: What the listener does. A guest in a session asks the host instead.

    private func askedHost(_ ask: RoomAsk) -> Bool { model.together.ask(ask) }

    func toggle() {
        if askedHost(.toggle) { return }
        play(!playing)
    }

    func play(_ on: Bool) {
        guard current != nil else { return }
        playing = on
        interrupted = false
        if !loading {
            if item == nil {
                // Restored from the last run, or stopped by an error.
                if on { load(at: index, position: start) }
            } else if on {
                activate()
                player.play()
            } else {
                player.pause()
            }
        }
        if !on { save() }
        changed()
    }

    func next() {
        if askedHost(.skip) { return }
        if index + 1 < rows.count { start(at: index + 1) } else if repeats == .all { start(at: 0) }
    }

    func previous() {
        if askedHost(.previous) { return }
        if position > 4 || index <= 0 { move(to: 0) } else { start(at: index - 1) }
    }

    func seek(to seconds: Double) {
        let to = max(0, seconds)
        if !askedHost(.seek(positionMs: UInt64(to * 1000))) { move(to: to) }
    }

    func jump(to row: Int) {
        if !askedHost(.jump(row: UInt32(row))) { start(at: row) }
    }

    /// Plays these from the one at `at`, in place of the queue.
    func playAll(_ tracks: [Track], at: Int = 0, source: String? = nil, position: Double = 0, shuffle: Bool = false) {
        guard tracks.indices.contains(at) else { return }
        if askedHost(.playNow(track: tracks[at])) { return }
        let new = tracks.map { row($0) }
        self.source = source
        shuffled = shuffle
        ordered = shuffle ? new.map(\.id) : []
        rows = shuffle ? new.shuffled() : new
        start(at: shuffle ? 0 : at, position: position)
    }

    /// Plays a song, and then songs like it.
    func playRadio(_ track: Track, mix: String? = nil) {
        if askedHost(.playNow(track: track)) { return }
        playAll([track])
        extend(mix)
    }

    /// Plays a mix that has no first song of its own: an artist's.
    func playMix(_ song: String, mix: String?) {
        model.attempt { [self] in playAll(try await model.core.radio(song: song, mix: mix)) }
    }

    func playNext(_ tracks: [Track]) {
        if model.together.guest {
            for track in tracks.reversed() { _ = askedHost(.playNext(track: track)) }
            return
        }
        insert(tracks.map { row($0) }, at: index + 1)
        model.say(tr("queue_next_added"))
    }

    func addToQueue(_ tracks: [Track]) {
        if model.together.guest {
            for track in tracks { _ = askedHost(.add(track: track)) }
            return
        }
        // Before what autoplay added, which only fills the end.
        insert(tracks.map { row($0) }, at: rows.indices.first { $0 > index && rows[$0].auto } ?? rows.count)
        model.say(tr("queue_added"))
    }

    func remove(_ row: QueueRow) {
        guard let at = rows.firstIndex(where: { $0.id == row.id }), at != index, !model.together.guest else { return }
        rows.remove(at: at)
        if at < index { index -= 1 }
        queueChanged()
    }

    func move(from: IndexSet, to: Int) {
        guard !model.together.guest else { return }
        let on = currentId
        rows.move(fromOffsets: from, toOffset: to)
        index = rows.firstIndex { $0.id == on } ?? index
        queueChanged()
    }

    func toggleShuffle() {
        guard !model.together.guest, !rows.isEmpty else { return }
        let on = currentId
        if shuffled {
            let place = Dictionary(uniqueKeysWithValues: ordered.enumerated().map { ($1, $0) })
            rows = rows.enumerated().sorted { (place[$0.element.id] ?? .max, $0.offset) < (place[$1.element.id] ?? .max, $1.offset) }.map(\.element)
        } else {
            ordered = rows.map(\.id)
            rows = Array(rows.prefix(index + 1)) + rows.dropFirst(index + 1).shuffled()
        }
        shuffled.toggle()
        index = rows.firstIndex { $0.id == on } ?? index
        queueChanged()
    }

    func cycleRepeat() {
        guard !model.together.guest else { return }
        repeats = repeats == .off ? .all : repeats == .all ? .one : .off
        dropAhead()
    }

    /// How fast it plays: the turntable's speed while a record of its plays.
    var rate: Float { recordSpeed ?? speed }

    func change(speed: Float) {
        self.speed = speed
        applySpeed()
    }

    func sleep(minutes: Int?) {
        sleepAfterSong = false
        sleepAt = minutes.map { Date.now.addingTimeInterval(Double($0) * 60) }
        if let minutes { model.say(tr("sleep_set", "\(minutes)")) }
    }

    func sleepAfterThisSong() {
        sleepAt = nil
        sleepAfterSong = true
        dropAhead()
        model.say(tr("sleep_set_end"))
    }

    // MARK: Where it is.

    var position: Double {
        guard !loading, item != nil else { return start }
        let at = player.currentTime().seconds
        return at.isFinite ? max(0, at) : 0
    }

    /// The song's length: the core's, as AVPlayer can take a file's for twice as long.
    var duration: Double {
        if let ms = stream?.durationMs { return Double(ms) / 1000 }
        if let length = item?.duration.seconds, length.isFinite, length > 0 { return length }
        return Double(current?.duration ?? 0)
    }

    // MARK: The turntable.

    /// `nil` when no record of the turntable's plays any more.
    func turn(at speed: Float?) {
        guard recordSpeed != speed else { return }
        recordSpeed = speed
        applySpeed()
    }

    private func applySpeed() {
        // A record's pitch goes with its speed; a song played faster keeps its own.
        for each in player.items() { each.audioTimePitchAlgorithm = recordSpeed != nil ? .varispeed : .timeDomain }
        player.defaultRate = rate
        if player.rate != 0 { player.rate = player.defaultRate }
        screen.update()
    }

    // MARK: Listen together: what the host plays.

    /// A song of the room's queue as a row of this one.
    private func row(_ of: RoomRow, id: Int? = nil) -> QueueRow {
        QueueRow(id: id ?? newId(), track: of.track, entry: of.entry, owner: of.owner, addedBy: of.addedBy)
    }

    func follow(_ queue: [RoomRow], at: Int, position: Double, play: Bool) {
        let same = queue.indices.contains(at) && queue[at].track.id == current?.id
        // The rows still there keep their ids, so that the list doesn't jump.
        let known = Dictionary(rows.compactMap { row in row.entry.map { ($0, row.id) } }) { first, _ in first }
        let on = currentId
        rows = queue.enumerated().map { i, each in
            row(each, id: same && i == at ? on : each.entry.flatMap { known[$0] }.flatMap { $0 == on ? nil : $0 })
        }
        source = nil
        shuffled = false
        guard rows.indices.contains(at) else { return stop() }
        if same {
            index = at
            follow(position: position, play: play)
        } else {
            start(at: at, position: position, play: play)
        }
    }

    func follow(position: Double, play on: Bool) {
        guard current != nil else { return }
        if abs(self.position - position) > 1.5 { move(to: position) }
        if on != playing { play(on) }
    }

    /// Puts in a song a guest added.
    func added(_ row: RoomRow, next: Bool) {
        insert([self.row(row)], at: next ? index + 1 : rows.count)
    }

    var roomRows: [RoomRow] {
        rows.map { RoomRow(track: $0.track, entry: $0.entry, owner: $0.owner, addedBy: $0.addedBy) }
    }

    // MARK: How it's done.

    private func newId() -> Int {
        lastId += 1
        return lastId
    }

    private func row(_ track: Track, auto: Bool = false) -> QueueRow { QueueRow(id: newId(), track: track, auto: auto) }

    /// What shows the player elsewhere: the lock screen, the turntable.
    private func changed() {
        screen.update()
        model.turntable?.playbackChanged()
    }

    private func insert(_ new: [QueueRow], at: Int) {
        guard !new.isEmpty else { return }
        guard current != nil else {
            rows = new
            return start(at: 0)
        }
        rows.insert(contentsOf: new, at: min(max(at, 0), rows.count))
        if shuffled { ordered += new.map(\.id) }
        queueChanged()
    }

    private func queueChanged() {
        if ahead?.row != nextRow?.id { dropAhead() }
        save()
        changed()
    }

    /// What plays by itself after this song.
    private var nextRow: QueueRow? {
        if repeats == .one || sleepAfterSong || model.together.guest { return nil }
        if index + 1 < rows.count { return rows[index + 1] }
        return repeats == .all ? rows.first : nil
    }

    private func start(at: Int, position: Double = 0, play: Bool = true) {
        guard rows.indices.contains(at) else { return }
        leftAt = counted ? self.position : 0
        counted = false
        index = at
        playing = play
        tried = []
        load(at: at, position: position)
        save(at: position)
        if at == rows.count - 1 { extend(nil) }
    }

    private func move(to seconds: Double) {
        start = seconds
        if !loading, item?.status == .readyToPlay {
            player.seek(to: CMTime(seconds: seconds, preferredTimescale: 1000), toleranceBefore: .zero, toleranceAfter: .zero) { [weak self] _ in
                Task { @MainActor in self?.changed() }
            }
        }
        changed()
    }

    private func load(at: Int, position: Double) {
        let row = rows[at]
        loadTask?.cancel()
        dropAhead()
        take(nil)
        player.removeAllItems()
        stream = nil
        start = position
        loading = true
        changed()
        askedAt = .now
        loadTask = Task {
            do {
                let found = try await model.core.resolve(track: row.track, without: tried)
                try Task.checkCancellation()
                guard let new = playerItem(found) else { throw CoreError.Failed(reason: tr("not_playable")) }
                logger.notice("found: \(found.codec, privacy: .public) from \(String(describing: found.origin), privacy: .public)")
                stream = found
                player.volume = volume(found)
                take(new)
                player.insert(new, after: nil)
            } catch {
                if error is CancellationError || Task.isCancelled { return }
                gaveUp(error)
            }
        }
    }

    /// Has the player's item, and watches whether it can be played.
    private func take(_ new: AVPlayerItem?) {
        item = new
        itemWatch = new?.observe(\.status) { [weak self] item, _ in
            let status = item.status
            Task { @MainActor in
                guard let self, item === self.item else { return }
                if status == .failed { self.onFailed() }
                if status == .readyToPlay, self.loading { self.onReady() }
            }
        }
    }

    /// The song on can start: only now, as an item that isn't ready can't be moved in.
    private func onReady() {
        logger.notice("ready")
        loading = false
        // In a session the host played on while this was looked for.
        if model.together.guest, playing { start += (ContinuousClock.now - askedAt) / .seconds(1) }
        if start > 0 { move(to: start) }
        applySpeed()
        if playing {
            activate()
            player.play()
        }
        changed()
    }

    private func playerItem(_ stream: AudioStream) -> AVPlayerItem? {
        guard let url = stream.kind == .local ? URL(filePath: stream.url) : URL(string: stream.url) else { return nil }
        // YouTube's addresses are only good for the client they were given to.
        let options: [String: Any]? = stream.userAgent.map { [AVURLAssetHTTPUserAgentKey: $0] }
        let item = AVPlayerItem(asset: AVURLAsset(url: url, options: options))
        item.audioTimePitchAlgorithm = recordSpeed != nil ? .varispeed : .timeDomain
        if stream.kind != .hls, let ms = stream.durationMs { item.forwardPlaybackEndTime = CMTime(value: Int64(ms), timescale: 1000) }
        return item
    }

    private func activate() {
        try? AVAudioSession.sharedInstance().setActive(true)
    }

    private func statusChanged() {
        guard player.timeControlStatus == .playing, !loading else { return }
        failures = 0
        count()
        changed()
    }

    private func interruption(_ type: AVAudioSession.InterruptionType?, _ options: AVAudioSession.InterruptionOptions) {
        switch type {
        case .began where playing:
            play(false)
            interrupted = true
        case .ended where interrupted:
            interrupted = false
            if options.contains(.shouldResume) { play(true) }
        default: break
        }
    }

    private func onFailed() {
        logger.warning("failed: \(String(describing: self.item?.error), privacy: .public)")
        // An address goes stale after some hours, a server refuses: another way in first.
        if let from = stream?.origin, !tried.contains(from), tried.count < 4 {
            let at = position
            tried.append(from)
            load(at: index, position: at)
        } else {
            gaveUp(nil)
        }
    }

    private func gaveUp(_ why: Error?) {
        let title = current?.title ?? ""
        failures += 1
        loading = false
        take(nil)
        player.removeAllItems()
        let hopeless = switch why as? CoreError {
        case .Offline, .SignInNeeded: true
        default: failures > 3
        }
        if !hopeless, let next = nextRow, let at = rows.firstIndex(where: { $0.id == next.id }) {
            model.say(tr("skipped", title))
            start(at: at)
            return
        }
        playing = false
        switch why as? CoreError {
        case .SignInNeeded: model.say(tr("sign_in_song"))
        case nil: model.say(tr("not_playable"))
        case let problem?: model.say(problem)
        }
        changed()
    }

    private func onEnded() {
        if model.together.guest { return }
        if repeats == .one, !sleepAfterSong {
            leftAt = duration
            counted = false
            player.seek(to: .zero) { [weak self] _ in
                Task { @MainActor in
                    self?.player.play()
                    self?.count()
                }
            }
        } else if sleepAfterSong {
            sleepAfterSong = false
            // The next is ready for the morning, and waits.
            if let next = nextRow, let at = rows.firstIndex(where: { $0.id == next.id }) { start(at: at, play: false) } else { play(false) }
        } else if let next = nextRow, let at = rows.firstIndex(where: { $0.id == next.id }) {
            start(at: at)
        } else {
            model.core.playEnded(position: duration)
            counted = false
            playing = false
            take(nil)
            player.removeAllItems()
            start = 0
            save(at: 0)
            changed()
        }
    }

    /// The player went on to the song it held ready.
    private func itemChanged() {
        guard let ahead, player.currentItem === ahead.item else { return }
        let length = duration
        self.ahead = nil
        aheadTask = nil
        player.actionAtItemEnd = .pause
        guard let at = rows.firstIndex(where: { $0.id == ahead.row }) else { return }
        index = at
        stream = ahead.stream
        take(ahead.item)
        start = 0
        tried = []
        leftAt = length
        counted = false
        player.volume = volume(ahead.stream)
        count()
        save(at: 0)
        if index == rows.count - 1 { extend(nil) }
        changed()
    }

    private func count() {
        guard !counted, let track = current else { return }
        counted = true
        heard = 0
        model.core.playStarted(track: track, leftAt: leftAt)
    }

    private func tick() {
        if let sleepAt, Date.now >= sleepAt {
            self.sleepAt = nil
            if playing { play(false) }
        }
        model.together.tick()
        guard !loading, player.timeControlStatus == .playing else { return }
        heard += 1
        if heard % 5 == 0 { model.core.playProgress(position: position) }
        if heard % 30 == 0 { save() }
        let left = duration - position
        if left > 0, left < 30, ahead == nil, aheadTask == nil, let next = nextRow { ready(next) }
    }

    private func ready(_ row: QueueRow) {
        aheadTask = Task {
            // One that can't be had is asked for again when its turn comes, which says why.
            guard let found = try? await model.core.resolve(track: row.track, without: []), !Task.isCancelled,
                  nextRow?.id == row.id, !loading, let new = playerItem(found), player.canInsert(new, after: nil) else { return }
            player.insert(new, after: nil)
            player.actionAtItemEnd = .advance
            ahead = (row.id, found, new)
        }
    }

    private func dropAhead() {
        aheadTask?.cancel()
        aheadTask = nil
        player.actionAtItemEnd = .pause
        if let ahead {
            player.remove(ahead.item)
            self.ahead = nil
        }
    }

    /// Fills the end of the queue with songs like the last one, when autoplay is on.
    private func extend(_ mix: String?) {
        // A record ends.
        if source?.hasPrefix(Turntable.source) == true { return }
        guard model.settings.autoplay, repeats == .off, !model.together.guest, let last = rows.last else { return }
        Task {
            // Without them the queue just ends.
            guard let more = try? await model.core.radio(song: last.track.id, mix: mix), rows.last?.id == last.id else { return }
            let have = Set(rows.map(\.track.id))
            rows += more.filter { !have.contains($0.id) }.map { row($0, auto: true) }
            queueChanged()
        }
    }

    func stop() {
        loadTask?.cancel()
        let at = position
        dropAhead()
        take(nil)
        player.removeAllItems()
        loading = false
        playing = false
        if counted { model.core.playEnded(position: at) }
        counted = false
        rows = []
        index = -1
        stream = nil
        save()
        changed()
    }

    private func volume(_ stream: AudioStream) -> Float {
        // Louder than YouTube's reference is turned down; quieter stays as it is, as there's
        // no turning up without clipping.
        guard model.settings.loudness, let over = stream.loudnessDb, over > 0 else { return 1 }
        return pow(10, -over / 20)
    }

    func loudnessChanged() {
        if let stream { player.volume = volume(stream) }
    }

    // MARK: From one run to the next.

    func save(at position: Double? = nil) {
        // A session's queue is the host's.
        guard model.together?.guest != true else { return }
        let from = max(0, index - 50)
        let songs = rows.dropFirst(from).prefix(250).map(\.track)
        model.core.saveQueue(queue: SavedQueue(songs: songs, index: UInt32(max(0, index - from)), position: position ?? self.position))
    }

    func restore() {
        guard let saved = model.core.savedQueue(), !saved.songs.isEmpty else { return }
        rows = saved.songs.map { row($0) }
        index = min(Int(saved.index), rows.count - 1)
        start = saved.position
    }
}

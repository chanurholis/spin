import SwiftUI

/// Listen together: the room this phone is in, as its host or a guest.
@MainActor
@Observable
final class Together {
    @ObservationIgnored private unowned let model: Model
    private var room: Room?
    private(set) var joined = false
    private(set) var members: [RoomMember] = []
    private(set) var you = ""
    private(set) var host = ""
    private(set) var control = false
    private(set) var add = true
    @ObservationIgnored private var guestsPlayNow = false

    init(_ model: Model) { self.model = model }

    var active: Bool { room != nil }
    var code: String { room?.code() ?? "" }
    var link: String { roomLink(code: code) }
    var hosting: Bool { room != nil && host == you }
    var guest: Bool { room != nil && host != you }

    var name: String {
        model.settings.roomName.isEmpty ? model.account.info?.name ?? UIDevice.current.name : model.settings.roomName
    }

    func create() { open(newRoomCode(), create: true) }

    func join(_ code: String) { open(code, create: false) }

    private func open(_ code: String, create: Bool) {
        leave()
        joined = false
        members = []
        control = false
        add = true
        // Until the relay says: whoever makes a room is its host.
        you = "me"
        host = create ? "me" : ""
        let ear = Ear()
        let new = Room(code: code, create: create, name: name, listener: ear)
        // One of an old room can still come in after it was left.
        ear.onEvent = { [weak self, weak new] event in
            guard let self, let new, self.room === new else { return }
            self.handle(event, from: new)
        }
        room = new
        if create { new.allow(control: control, add: add, playNow: false, waiting: nil) }
    }

    func allow(control: Bool? = nil, add: Bool? = nil) {
        self.control = control ?? self.control
        self.add = add ?? self.add
        room?.allow(control: self.control, add: self.add, playNow: false, waiting: nil)
    }

    func leave() {
        guard let left = room else { return }
        let hosted = hosting
        room = nil
        joined = false
        left.leave(end: hosted)
        if !hosted { model.playback.play(false) }
    }

    /// For a guest, asks the host in place of doing it here. False for everyone else.
    func ask(_ what: RoomAsk) -> Bool {
        guard guest else { return false }
        let track: Track? = switch what {
        case .add(let track), .playNext(let track), .playNow(let track): track
        default: nil
        }
        if let track, isBandcamp(id: track.id) {
            model.say(tr("together_no_bandcamp"))
        } else if track != nil ? !add : !control {
            model.say(tr("together_not_allowed"))
        } else {
            if case .playNow(let track) = what, !guestsPlayNow { room?.ask(ask: .playNext(track: track)) } else { room?.ask(ask: what) }
            if track != nil { model.say(tr("together_asked")) }
        }
        return true
    }

    /// Once a second: the core sends the room only what guests would notice.
    func tick() {
        guard hosting, joined, let playback = model.playback else { return }
        room?.publish(rows: playback.roomRows, index: UInt32(max(0, playback.index)), positionMs: UInt64(playback.position * 1000), playing: playback.playing)
    }

    private func handle(_ event: RoomEvent, from: Room) {
        let playback = model.playback!
        switch event {
        case .joined(let you, let host, let members, let guestsControl, let guestsAdd):
            joined = true
            self.you = you
            self.host = host
            self.members = members
            if hosting {
                from.allow(control: control, add: add, playNow: false, waiting: nil)
            } else {
                control = guestsControl
                add = guestsAdd
            }
        case .members(let host, let members):
            self.host = host
            self.members = members
        case .allowed(let guestsControl, let guestsAdd):
            control = guestsControl
            add = guestsAdd
        case .queue(let rows, let index, let now, let playNow):
            guestsPlayNow = playNow
            playback.follow(rows, at: Int(index), position: Double(now.positionMs) / 1000, play: now.playing)
        case .playback(let now):
            if playback.current?.id == now.song { playback.follow(position: Double(now.positionMs) / 1000, play: now.playing) }
        case .asked(_, let ask, let row):
            asked(ask, row)
        case .notice(let text):
            model.say(text)
        case .reconnecting:
            joined = false
        case .closed(let reason):
            let hosted = hosting
            room = nil
            joined = false
            if !hosted { playback.play(false) }
            model.say(reason)
        }
    }

    private func asked(_ ask: RoomAsk, _ row: RoomRow) {
        let playback = model.playback!
        switch ask {
        case .add: playback.added(row, next: false)
        case .playNext: playback.added(row, next: true)
        case .playNow:
            let first = playback.current == nil
            playback.added(row, next: true)
            if !first { playback.next() }
        case .toggle: playback.toggle()
        case .skip: playback.next()
        case .previous: playback.previous()
        case .seek(let ms): playback.seek(to: Double(ms) / 1000)
        case .jump(let row): playback.jump(to: Int(row))
        }
    }
}

/// Brings what the room's threads say to the main one.
private final class Ear: RoomListener, @unchecked Sendable {
    // Set on the main thread, right after the room is made, and read there.
    var onEvent: (@MainActor (RoomEvent) -> Void)?

    func happened(event: RoomEvent) {
        DispatchQueue.main.async { MainActor.assumeIsolated { self.onEvent?(event) } }
    }
}

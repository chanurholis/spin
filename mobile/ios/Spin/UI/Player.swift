import AVKit
import SwiftUI

/// The bar over the tabs: the record on, turning.
struct MiniPlayer: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        let playback = model.playback!
        if let track = playback.current {
            HStack(spacing: 4) {
                Button { model.nav.player = .art } label: {
                    HStack(spacing: 10) {
                        RecordView(url: track.artwork.small, spinning: playback.playing && !playback.loading, boxed: track.artwork.boxed).frame(width: 46)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(track.title).font(.name).foregroundStyle(palette.ink)
                            Text(track.artistLine).font(.detail).foregroundStyle(palette.dim)
                        }
                        .lineLimit(1)
                        Spacer(minLength: 0)
                    }
                    .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityHint(tr("now_playing"))
                if !layout.compact {
                    LikeButton(track: track)
                    IconButton("backward.fill", tr("previous")) { playback.previous() }
                }
                PlayButton(size: 44, symbol: 21)
                IconButton("forward.fill", tr("next")) { playback.next() }
                if !layout.compact {
                    IconButton("quote.bubble", tr("lyrics")) { model.nav.player = .lyrics }
                }
            }
            .padding(.leading, 8)
            .padding(.trailing, 4)
            .padding(.vertical, 6)
            .background(alignment: .bottom) {
                TimelineView(.periodic(from: .now, by: 1)) { _ in
                    let along = playback.duration > 0 ? min(1, playback.position / playback.duration) : 0
                    palette.line.overlay { palette.red.scaleEffect(x: along, anchor: .leading) }
                        .frame(height: 2)
                        .padding(.horizontal, 14)
                }
            }
            .background(palette.raised, in: .rect(cornerRadius: 14))
            .gesture(DragGesture(minimumDistance: 24).onEnded { if $0.translation.height < -40 { model.nav.player = .art } })
        }
    }
}

struct PlayButton: View {
    let size: CGFloat
    let symbol: CGFloat
    var fill = Color.clear
    var tint: Color?
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        let playback = model.playback!
        Button { playback.toggle() } label: {
            ZStack {
                Circle().fill(fill)
                // Still a button: a second tap stops what's coming.
                if playback.loading, playback.playing {
                    ProgressView().tint(tint ?? palette.ink)
                } else {
                    Image(systemName: playback.playing ? "pause.fill" : "play.fill")
                        .font(.system(size: symbol))
                        .foregroundStyle(tint ?? palette.ink)
                        .contentTransition(.symbolEffect(.replace))
                }
            }
            .frame(width: size, height: size)
            .contentShape(.circle)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(tr(playback.playing ? "pause" : "play"))
    }
}

struct LikeButton: View {
    let track: Track
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        let liked = model.account.rating(track) == .like
        IconButton(liked ? "heart.fill" : "heart", tr(liked ? "unlike" : "like"), tint: liked ? palette.redText : nil) {
            model.account.rate(track, liked ? .none : .like)
        }
        .sensoryFeedback(.success, trigger: liked) { !$0 && $1 }
        .task(id: track.id) { await model.account.wantRating(track) }
    }
}

/// The whole player, dark in the cover's color whatever the theme.
struct NowPlaying: View {
    let panel: Panel
    @Environment(Model.self) private var model
    @Environment(\.frame) private var layout
    @State private var tone = Color(hex: 0x26262C)
    @State private var pulled: CGFloat = 0

    var body: some View {
        if let track = model.playback.current {
            Group {
                if layout.twoColumns {
                    HStack(spacing: 36) {
                        VStack(spacing: 0) {
                            top(track)
                            Sleeve(track: track)
                            Controls(track: track)
                            if !layout.short { Tools(panel: panel, aside: true) }
                        }
                        .frame(maxWidth: .infinity)
                        Group { if panel == .queue { QueueList() } else { LyricsView(track: track) } }
                            .frame(maxWidth: .infinity)
                    }
                    .padding(.horizontal, layout.short ? 16 : 40)
                    .padding(.vertical, layout.short ? 2 : 16)
                } else {
                    VStack(spacing: 0) {
                        top(track)
                        Group {
                            switch panel {
                            case .art: Sleeve(track: track)
                            case .lyrics: LyricsView(track: track)
                            case .queue: QueueList()
                            }
                        }
                        .frame(maxHeight: .infinity)
                        Controls(track: track)
                        Tools(panel: panel, aside: false)
                    }
                    .padding(.horizontal, layout.compact ? 24 : layout.width * 0.12)
                    .padding(.vertical, 8)
                }
            }
            .background { tone.ignoresSafeArea().animation(.easeInOut(duration: 0.5), value: tone) }
            .offset(y: pulled)
            .task(id: track.artwork) { tone = await coverTone(track.artwork.medium ?? track.artwork.small) }
            .accessibilityAddTraits(.isModal)
            .accessibilityAction(.escape) { model.nav.player = nil }
        } else {
            Color.clear.onAppear { model.nav.player = nil }
        }
    }

    private func top(_ track: Track) -> some View {
        HStack {
            IconButton("chevron.down", tr("close")) { model.nav.player = nil }
            Text(layout.short ? "" : track.album?.name ?? tr("now_playing"))
                .font(.name)
                .foregroundStyle(.white)
                .lineLimit(1)
                .frame(maxWidth: .infinity)
            SongMore(track: track)
        }
        .contentShape(.rect)
        .gesture(
            DragGesture()
                .onChanged { pulled = max(0, $0.translation.height) }
                .onEnded { end in
                    if end.translation.height > 90 || end.predictedEndTranslation.height > 260 { model.nav.player = nil }
                    withAnimation(.snappy) { pulled = 0 }
                }
        )
    }
}

/// The sleeve with its record half out of it, which goes back in when the music stops.
private struct Sleeve: View {
    let track: Track
    @Environment(Model.self) private var model

    var body: some View {
        let playback = model.playback!
        GeometryReader { room in
            // The sleeve and as much of the record as sticks out of it.
            let side = min(room.size.width / 1.225, room.size.height)
            ZStack(alignment: .leading) {
                RecordView(url: track.artwork.medium, spinning: playback.playing && !playback.loading, boxed: track.artwork.boxed)
                    .frame(width: side * 0.94)
                    .offset(x: side * 0.285 * (playback.playing ? 1 : 0.25))
                Cover(track.artwork.large ?? track.artwork.medium, boxed: track.artwork.boxed, radius: 5)
                    .frame(width: side)
                    .shadow(color: .black.opacity(0.45), radius: 18, y: 8)
            }
            .frame(width: side * 1.225, height: side, alignment: .leading)
            .frame(width: room.size.width, height: room.size.height)
            .animation(.easeInOut(duration: 0.7), value: playback.playing)
        }
        .padding(.vertical, 12)
        // The record comes out on the right in every language, as a sleeve is made.
        .environment(\.layoutDirection, .leftToRight)
    }
}

private struct Controls: View {
    let track: Track
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        let playback = model.playback!
        VStack(spacing: layout.short ? 0 : 6) {
            HStack {
                VStack(alignment: .leading, spacing: 3) {
                    Text(track.title).font(layout.short ? .name : .hero).foregroundStyle(palette.ink)
                    if let artist = track.artists.lazy.compactMap(\.id).first {
                        Button(track.artistLine) { model.nav.open(.artist(artist)) }.buttonStyle(.plain).foregroundStyle(palette.dim)
                    } else {
                        Text(track.artistLine).foregroundStyle(palette.dim)
                    }
                }
                .font(.subheadline)
                .lineLimit(1)
                Spacer(minLength: 8)
                LikeButton(track: track)
            }
            SeekBar()
            HStack {
                IconButton("shuffle", tr("shuffle"), tint: playback.shuffled ? palette.redText : nil) { playback.toggleShuffle() }
                    .accessibilityAddTraits(playback.shuffled ? .isSelected : [])
                Spacer()
                IconButton("backward.fill", tr("previous"), size: 54, symbol: 27) { playback.previous() }
                Spacer()
                PlayButton(size: layout.short ? 52 : 68, symbol: layout.short ? 22 : 28, fill: .white, tint: Color(hex: 0x111111))
                Spacer()
                IconButton("forward.fill", tr("next"), size: 54, symbol: 27) { playback.next() }
                Spacer()
                IconButton(
                    playback.repeats == .one ? "repeat.1" : "repeat",
                    tr(playback.repeats == .off ? "repeat_off" : playback.repeats == .all ? "repeat_all" : "repeat_one"),
                    tint: playback.repeats == .off ? nil : palette.redText
                ) { playback.cycleRepeat() }
            }
        }
    }
}

private struct SeekBar: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @State private var held: Double?

    var body: some View {
        let playback = model.playback!
        TimelineView(.periodic(from: .now, by: 0.25)) { _ in
            let length = playback.duration
            let along = held ?? (length > 0 ? min(1, playback.position / length) : 0)
            VStack(spacing: 0) {
                GeometryReader { room in
                    let wide = room.size.width
                    ZStack(alignment: .leading) {
                        Capsule().fill(palette.line).frame(height: 5)
                        Capsule().fill(.white).frame(width: wide * along, height: 5)
                        Circle().fill(.white).frame(width: held != nil ? 20 : 15).position(x: wide * along, y: room.size.height / 2)
                    }
                    .frame(height: room.size.height)
                    .contentShape(.rect)
                    .gesture(
                        DragGesture(minimumDistance: 0)
                            .onChanged { held = min(max($0.location.x / wide, 0), 1) }
                            .onEnded { end in
                                playback.seek(to: min(max(end.location.x / wide, 0), 1) * length)
                                held = nil
                            }
                    )
                }
                .frame(height: 34)
                .environment(\.layoutDirection, .leftToRight)
                HStack {
                    Text(clock(along * length))
                    Spacer()
                    Text(clock(length))
                }
                .font(.detail.monospacedDigit())
                .foregroundStyle(palette.dim)
            }
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(tr("seek"))
            .accessibilityValue("\(clock(along * length)) / \(clock(length))")
            .accessibilityAdjustableAction { playback.seek(to: playback.position + ($0 == .increment ? 10 : -10)) }
        }
    }
}

/// What else the player shows, or opens.
private struct Tools: View {
    let panel: Panel
    let aside: Bool
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        let nav = model.nav
        let playback = model.playback!
        HStack {
            tool("quote.bubble", "lyrics", on: panel == .lyrics || aside && panel == .art) { nav.player = panel == .lyrics ? .art : .lyrics }
            Spacer()
            tool("opticaldisc", "nav_turntable") { nav.go(.turntable) }
            Spacer()
            Menu {
                Picker(tr("speed"), selection: Binding { playback.speed } set: { playback.change(speed: $0) }) {
                    ForEach([0.75, 1, 1.25, 1.5, 2] as [Float], id: \.self) { Text(tr("speed_value", $0.formatted())).tag($0) }
                }
                Section(tr("sleep_timer")) {
                    if playback.sleepAt != nil || playback.sleepAfterSong { Button(tr("sleep_off")) { playback.sleep(minutes: nil) } }
                    ForEach([15, 30, 45, 60], id: \.self) { minutes in Button(tr("sleep_minutes", "\(minutes)")) { playback.sleep(minutes: minutes) } }
                    Button(tr("sleep_end")) { playback.sleepAfterThisSong() }
                }
            } label: {
                Image(systemName: "moon.zzz")
                    .font(.system(size: 19, weight: .medium))
                    .foregroundStyle(playback.sleepAt != nil || playback.sleepAfterSong ? palette.redText : palette.ink)
                    .frame(width: 44, height: 44)
            }
            .accessibilityLabel(tr("sleep_timer"))
            Spacer()
            RoutePicker().frame(width: 44, height: 44).accessibilityLabel(tr("output"))
            Spacer()
            tool("person.2", "nav_together", on: model.together.active) { nav.open(.together) }
            Spacer()
            tool("list.bullet", "queue", on: panel == .queue) { nav.player = panel == .queue ? .art : .queue }
        }
        .padding(.top, 8)
    }

    private func tool(_ icon: String, _ label: String, on: Bool = false, action: @escaping () -> Void) -> some View {
        IconButton(icon, tr(label), tint: on ? palette.redText : nil, fill: on ? palette.raised : .clear, action: action)
            .accessibilityAddTraits(on ? .isSelected : [])
    }
}

/// The system's own list of speakers: AirPlay and Bluetooth.
private struct RoutePicker: UIViewRepresentable {
    func makeUIView(context: Context) -> AVRoutePickerView {
        let view = AVRoutePickerView()
        view.tintColor = .white
        view.activeTintColor = UIColor(Color(hex: 0xFF8793))
        return view
    }

    func updateUIView(_ view: AVRoutePickerView, context: Context) {}
}

/// The queue, in the player: a tap jumps to a song, a long press moves it, a swipe takes
/// it out.
struct QueueList: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        let playback = model.playback!
        let guest = model.together.guest
        if playback.rows.isEmpty {
            NoticeView(text: tr("queue_empty"), icon: "list.bullet")
        } else {
            ScrollViewReader { scroll in
                List {
                    ForEach(playback.rows) { row in
                        let at = playback.rows.firstIndex(of: row) ?? 0
                        SongRow(track: row.track, detail: row.addedBy.map { tr("together_added_by", $0) }, inset: 0) {
                            playback.jump(to: at)
                        } end: {
                            if !guest { Image(systemName: "line.3.horizontal").foregroundStyle(palette.dim).frame(width: 36).accessibilityHidden(true) }
                        }
                        .opacity(at < playback.index ? 0.5 : 1)
                        .deleteDisabled(guest || at == playback.index)
                        .moveDisabled(guest)
                        .listRowBackground(Color.clear)
                        .listRowSeparator(.hidden)
                        .listRowInsets(EdgeInsets())
                    }
                    .onMove { playback.move(from: $0, to: $1) }
                    .onDelete { at in at.map { playback.rows[$0] }.forEach { playback.remove($0) } }
                }
                .listStyle(.plain)
                .scrollContentBackground(.hidden)
                .onAppear { if let id = playback.currentId { scroll.scrollTo(id, anchor: .top) } }
            }
        }
    }
}

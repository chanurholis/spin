import SwiftUI

/// A record with the cover as its label, turning at 33⅓ while `spinning`.
struct RecordView: View {
    let url: String?
    let spinning: Bool
    var boxed = false
    @Environment(\.accessibilityReduceMotion) private var still
    @State private var turn = Turn()

    var body: some View {
        GeometryReader { room in
            let side = min(room.size.width, room.size.height)
            ZStack {
                Canvas { context, size in
                    let r = side / 2
                    let middle = CGPoint(x: size.width / 2, y: size.height / 2)
                    func circle(_ radius: CGFloat) -> Path { Path(ellipseIn: CGRect(x: middle.x - radius, y: middle.y - radius, width: radius * 2, height: radius * 2)) }
                    context.fill(circle(r), with: .color(Color(hex: 0x101013)))
                    for groove in stride(from: r * 0.52, to: r * 0.96, by: 2.6) {
                        context.stroke(circle(groove), with: .color(.white.opacity(0.05)), lineWidth: 0.7)
                    }
                    // The light doesn't turn with the record.
                    for from in [-145.0, 35] {
                        var beam = Path()
                        beam.move(to: middle)
                        beam.addArc(center: middle, radius: r, startAngle: .degrees(from), endAngle: .degrees(from + 26), clockwise: false)
                        context.fill(beam, with: .color(.white.opacity(0.07)))
                    }
                }
                TimelineView(.animation(paused: !spinning || still)) { time in
                    Cover(url, boxed: boxed, round: true)
                        .frame(width: side * 0.46, height: side * 0.46)
                        .rotationEffect(.degrees(turn.at(time.date, spinning: spinning && !still)))
                }
                Circle().fill(Color(hex: 0xD9D8D6)).frame(width: side * 0.05)
            }
            .frame(width: room.size.width, height: room.size.height)
        }
        .aspectRatio(1, contentMode: .fit)
        .accessibilityHidden(true)
    }
}

/// How far a record has turned: it stays where it was when it stops.
private final class Turn {
    private var degrees = 0.0
    private var last: Date?

    func at(_ now: Date, spinning: Bool) -> Double {
        if spinning, let last { degrees = (degrees + min(now.timeIntervalSince(last), 0.1) * 200).truncatingRemainder(dividingBy: 360) }
        last = spinning ? now : nil
        return degrees
    }
}

/// A round button with a symbol, 44 across for a finger.
struct IconButton: View {
    let icon: String
    let label: String
    var tint: Color?
    var fill = Color.clear
    var size: CGFloat = 44
    var symbol: CGFloat = 19
    let action: () -> Void
    @Environment(\.palette) private var palette
    @Environment(\.isEnabled) private var enabled

    init(_ icon: String, _ label: String, tint: Color? = nil, fill: Color = .clear, size: CGFloat = 44, symbol: CGFloat = 19, action: @escaping () -> Void) {
        self.icon = icon
        self.label = label
        self.tint = tint
        self.fill = fill
        self.size = size
        self.symbol = symbol
        self.action = action
    }

    var body: some View {
        Button(action: action) {
            Image(systemName: icon)
                .font(.system(size: symbol, weight: .medium))
                .foregroundStyle((tint ?? palette.ink).opacity(enabled ? 1 : 0.35))
                .frame(width: size, height: size)
                .background(fill, in: .circle)
                .contentShape(.circle)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
    }
}

/// A pill with words. `main` is the page's one red button.
struct Pill: View {
    let text: String
    var icon: String?
    var main = false
    var wide = false
    let action: () -> Void
    @Environment(\.palette) private var palette
    @Environment(\.isEnabled) private var enabled

    init(_ text: String, icon: String? = nil, main: Bool = false, wide: Bool = false, action: @escaping () -> Void) {
        self.text = text
        self.icon = icon
        self.main = main
        self.wide = wide
        self.action = action
    }

    var body: some View {
        Button(action: action) {
            HStack(spacing: 8) {
                if let icon { Image(systemName: icon) }
                Text(text).lineLimit(1)
            }
            .font(.name)
            .foregroundStyle(main ? palette.onRed : palette.ink)
            .padding(.horizontal, 20)
            .frame(maxWidth: wide ? .infinity : nil, minHeight: 46)
            .background(main ? palette.red : palette.raised, in: .capsule)
            .opacity(enabled ? 1 : 0.4)
        }
        .buttonStyle(.plain)
    }
}

struct Chip: Identifiable {
    let id: String
    let text: String
    let on: Bool
    let action: () -> Void
}

struct Chips: View {
    let chips: [Chip]
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(chips) { chip in
                    Button(action: chip.action) {
                        Text(chip.text)
                            .font(.detail.weight(.medium))
                            .foregroundStyle(chip.on ? palette.ground : palette.ink)
                            .padding(.horizontal, 15)
                            .frame(minHeight: 36)
                            .background(chip.on ? palette.ink : palette.raised, in: .capsule)
                            // The pill is 36 high, what takes the finger 44.
                            .padding(.vertical, 4)
                            .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(chip.on ? .isSelected : [])
                }
            }
            .padding(.horizontal, layout.gutter)
        }
    }
}

struct ShelfTitle: View {
    let text: String
    var onAll: (() -> Void)?
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    init(_ text: String, onAll: (() -> Void)? = nil) {
        self.text = text
        self.onAll = onAll
    }

    var body: some View {
        HStack {
            Text(text).font(.shelf).foregroundStyle(palette.ink).lineLimit(2).accessibilityAddTraits(.isHeader)
            Spacer(minLength: 12)
            if let onAll {
                Button(tr("show_all"), action: onAll).font(.name).foregroundStyle(palette.redText).frame(minHeight: 44)
            }
        }
        .padding(.horizontal, layout.gutter)
        .padding(.top, 14)
        .frame(minHeight: 44)
    }
}

/// A song in a list.
struct SongRow<End: View>: View {
    let track: Track
    var number: Int?
    var detail: String?
    var inset: CGFloat?
    var row: ListRow?
    /// The playlist it's in, when that's yours.
    var playlist: String?
    let action: () -> Void
    @ViewBuilder var end: () -> End
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        let on = model.playback.current?.id == track.id
        HStack(spacing: 0) {
            Button(action: action) {
                HStack(spacing: 12) {
                    if on {
                        RecordView(url: track.artwork.small, spinning: model.playback.playing, boxed: track.artwork.boxed).frame(width: number != nil ? 32 : 48)
                    } else if let number {
                        Text("\(number)").font(.subheadline.monospacedDigit()).foregroundStyle(palette.dim).frame(width: 32)
                    } else {
                        Cover(track.artwork.small, boxed: track.artwork.boxed, radius: 6).frame(width: 48)
                    }
                    VStack(alignment: .leading, spacing: 2) {
                        Text(track.title).font(.name).foregroundStyle(on ? palette.redText : palette.ink)
                        HStack(spacing: 5) {
                            if track.explicit { Image(systemName: "e.square.fill").accessibilityLabel(tr("explicit")) }
                            if model.downloads.has(track.id) { Image(systemName: "arrow.down.circle.fill").accessibilityLabel(tr("downloaded")) }
                            Text(detail ?? track.artistLine)
                        }
                        .font(.detail)
                        .foregroundStyle(palette.dim)
                    }
                    .lineLimit(1)
                    Spacer(minLength: 0)
                }
                .padding(.vertical, 6)
                .padding(.leading, inset ?? layout.gutter)
                .frame(minHeight: 60)
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .contextMenu { SongMenu(track: track, row: row, playlist: playlist) }
            end()
        }
        .padding(.trailing, 4)
    }
}

extension SongRow where End == SongMore {
    init(track: Track, number: Int? = nil, detail: String? = nil, row: ListRow? = nil, playlist: String? = nil, action: @escaping () -> Void) {
        self.init(track: track, number: number, detail: detail, inset: nil, row: row, playlist: playlist, action: action) {
            SongMore(track: track, row: row, playlist: playlist)
        }
    }
}

/// The three dots at a song's end.
struct SongMore: View {
    let track: Track
    var row: ListRow?
    var playlist: String?
    @Environment(\.palette) private var palette

    var body: some View {
        Menu {
            SongMenu(track: track, row: row, playlist: playlist)
        } label: {
            Image(systemName: "ellipsis").foregroundStyle(palette.dim).frame(width: 44, height: 48).contentShape(.rect)
        }
        .accessibilityLabel(tr("more"))
    }
}

/// An album, playlist, artist or song as a card.
struct TileCard: View {
    let tile: Tile
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        Button {
            if case .song(let track) = tile.target { model.playback.playRadio(track) } else { model.nav.open(tile.target) }
        } label: {
            VStack(alignment: tile.round ? .center : .leading, spacing: 2) {
                Cover(tile.artwork, round: tile.round).padding(.bottom, 6)
                Text(tile.title).font(.name).foregroundStyle(palette.ink)
                if !tile.subtitle.isEmpty { Text(tile.subtitle).font(.detail).foregroundStyle(palette.dim) }
            }
            .lineLimit(1)
            .frame(maxWidth: .infinity, alignment: tile.round ? .center : .leading)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .contextMenu {
            if case .song(let track) = tile.target { SongMenu(track: track) }
        }
    }
}

struct TileRow: View {
    let tiles: [Tile]
    @Environment(\.frame) private var layout

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            LazyHStack(alignment: .top, spacing: 14) {
                ForEach(Array(tiles.enumerated()), id: \.offset) { TileCard(tile: $1).frame(width: layout.card) }
            }
            .padding(.horizontal, layout.gutter)
        }
    }
}

/// Songs four to a column, to be swiped through.
struct SongColumns: View {
    let tracks: [Track]
    @Environment(Model.self) private var model
    @Environment(\.frame) private var layout

    var body: some View {
        let wide = layout.compact ? layout.width * 0.88 : 340
        ScrollView(.horizontal, showsIndicators: false) {
            LazyHGrid(rows: Array(repeating: GridItem(.fixed(62), spacing: 0), count: min(4, max(1, tracks.count))), spacing: 0) {
                ForEach(tracks, id: \.id) { track in
                    SongRow(track: track) { model.playback.playRadio(track) }.frame(width: wide)
                }
            }
            .scrollTargetLayout()
        }
        .scrollTargetBehavior(.viewAligned)
    }
}

struct ShelfView: View {
    let shelf: Shelf

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            ShelfTitle(shelf.title)
            switch shelf.items {
            case .tiles(let tiles): TileRow(tiles: tiles)
            case .songs(let tracks): SongColumns(tracks: tracks)
            }
        }
    }
}

/// A grid of cards.
struct TileGrid: View {
    let tiles: [Tile]
    @Environment(\.frame) private var layout

    var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: layout.card, maximum: 240), spacing: 14, alignment: .top)], spacing: 16) {
            ForEach(Array(tiles.enumerated()), id: \.offset) { TileCard(tile: $1) }
        }
        .padding(.horizontal, layout.gutter)
    }
}

struct Spinner: View {
    var body: some View { ProgressView().controlSize(.large).frame(maxWidth: .infinity).padding(28) }
}

/// Something to say in the middle of a page, and what can be done about it.
struct NoticeView: View {
    var title: String?
    var text: String?
    var icon = "music.note"
    var action: (name: String, run: () -> Void)?
    @Environment(\.palette) private var palette

    var body: some View {
        VStack(spacing: 10) {
            Image(systemName: icon).font(.system(size: 32)).foregroundStyle(palette.dim).accessibilityHidden(true)
            if let title { Text(title).font(.shelf).foregroundStyle(palette.ink) }
            if let text { Text(text).font(.subheadline).foregroundStyle(palette.dim) }
            if let action { Pill(action.name, action: action.run).padding(.top, 8) }
        }
        .multilineTextAlignment(.center)
        .frame(maxWidth: .infinity)
        .padding(.horizontal, 32)
        .padding(.vertical, 48)
    }
}

struct Problem: View {
    let problem: Error
    let retry: () -> Void
    @Environment(Model.self) private var model

    var body: some View {
        switch problem as? CoreError {
        case .Offline:
            VStack(spacing: 0) {
                NoticeView(title: tr("offline_title"), text: tr("offline_text"), icon: "wifi.slash", action: (tr("offline_open"), { model.nav.open(.downloads) }))
                Button(tr("retry"), action: retry).font(.name).frame(minHeight: 44)
            }
        case .SignInNeeded:
            NoticeView(text: tr("sign_in_needed"), icon: "person.crop.circle", action: (tr("sign_in"), { model.nav.sheet = .signIn }))
        default:
            NoticeView(title: tr("failed_title"), text: model.words(problem), icon: "exclamationmark.triangle", action: (tr("retry"), retry))
        }
    }
}

/// Loads a page's content once, and keeps it so that coming back to the page shows it at
/// once. What `content` sets, a longer list, is kept too.
struct Loading<Value, Content: View>: View {
    let key: String
    let load: () async throws -> Value
    @ViewBuilder let content: (Binding<Value>) -> Content
    @Environment(Model.self) private var model
    @State private var value: Value?
    @State private var problem: Error?
    @State private var round = 0

    init(_ key: String, load: @escaping () async throws -> Value, @ViewBuilder content: @escaping (Binding<Value>) -> Content) {
        self.key = key
        self.load = load
        self.content = content
    }

    var body: some View {
        Group {
            if let value {
                content(Binding {
                    self.value ?? value
                } set: {
                    self.value = $0
                    model.keep($0, as: key)
                })
            } else if let problem {
                Problem(problem: problem) { round += 1 }
            } else {
                Spinner()
            }
        }
        .task(id: "\(key) \(model.account.version) \(round)") {
            problem = nil
            value = model.page(key) as? Value
            guard value == nil else { return }
            do {
                let new = try await load()
                if Task.isCancelled { return }
                model.keep(new, as: key)
                value = new
            } catch {
                if !Task.isCancelled { problem = error }
            }
        }
    }
}

/// At a list's end while there's more of it: gets it when it's scrolled to.
struct MoreAtEnd: View {
    let next: String?
    let load: () async -> Void

    var body: some View {
        if let next { Spinner().task(id: next) { await load() } }
    }
}

/// A row of a settings card.
struct SettingRow<End: View>: View {
    let title: String
    var detail: String?
    var icon: String?
    var action: (() -> Void)?
    @ViewBuilder var end: () -> End
    @Environment(\.palette) private var palette

    var body: some View {
        if let action {
            Button(action: action) { row }.buttonStyle(.plain)
        } else {
            row
        }
    }

    private var row: some View {
        HStack(spacing: 12) {
            if let icon { Image(systemName: icon).foregroundStyle(palette.dim).frame(width: 24) }
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.subheadline).foregroundStyle(palette.ink)
                if let detail { Text(detail).font(.detail).foregroundStyle(palette.dim) }
            }
            Spacer(minLength: 8)
            end()
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 8)
        .frame(minHeight: 52)
        .contentShape(.rect)
    }
}

extension SettingRow where End == Chevron {
    init(_ title: String, detail: String? = nil, icon: String? = nil, action: @escaping () -> Void) {
        self.init(title: title, detail: detail, icon: icon, action: action) { Chevron() }
    }
}

struct Chevron: View {
    @Environment(\.palette) private var palette
    var body: some View { Image(systemName: "chevron.forward").font(.footnote.weight(.semibold)).foregroundStyle(palette.dim) }
}

struct SwitchRow: View {
    let title: String
    var detail: String?
    @Binding var on: Bool
    @Environment(\.palette) private var palette

    var body: some View {
        Toggle(isOn: $on) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.subheadline).foregroundStyle(palette.ink)
                if let detail { Text(detail).font(.detail).foregroundStyle(palette.dim) }
            }
        }
        .tint(palette.red)
        .padding(.horizontal, 14)
        .padding(.vertical, 8)
        .frame(minHeight: 52)
    }
}

/// Rows that belong together.
struct SettingCard<Content: View>: View {
    @ViewBuilder let content: Content
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        VStack(spacing: 0) { content }
            .background(palette.surface, in: .rect(cornerRadius: 14))
            .padding(.horizontal, layout.gutter)
    }
}

/// Puts views next to each other and goes on below when a line is full: a hero's buttons,
/// the words of a lyric.
struct Flow: Layout {
    var spacing: CGFloat = 8
    var line: CGFloat = 8
    var alignment = HorizontalAlignment.leading

    private func lines(_ views: Subviews, width: CGFloat) -> [(items: [(index: Int, size: CGSize)], width: CGFloat, height: CGFloat)] {
        var lines: [(items: [(index: Int, size: CGSize)], width: CGFloat, height: CGFloat)] = []
        for (i, view) in views.enumerated() {
            let size = view.sizeThatFits(ProposedViewSize(width: width, height: nil))
            if let last = lines.last, last.width + spacing + size.width <= width {
                lines[lines.count - 1].items.append((i, size))
                lines[lines.count - 1].width += spacing + size.width
                lines[lines.count - 1].height = max(last.height, size.height)
            } else {
                lines.append(([(i, size)], size.width, size.height))
            }
        }
        return lines
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let all = lines(subviews, width: proposal.width ?? .infinity)
        let height = all.map(\.height).reduce(0, +) + line * CGFloat(max(0, all.count - 1))
        return CGSize(width: proposal.width ?? all.map(\.width).max() ?? 0, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        for each in lines(subviews, width: bounds.width) {
            let free = bounds.width - each.width
            var x = bounds.minX + (alignment == .center ? free / 2 : alignment == .trailing ? free : 0)
            for item in each.items {
                subviews[item.index].place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(item.size))
                x += item.size.width + spacing
            }
            y += each.height + line
        }
    }
}

/// `1234567` as `1.2M`, in the phone's language.
func short(_ count: UInt64) -> String { Int64(clamping: count).formatted(.number.notation(.compactName)) }

/// `3:38`.
func clock(_ seconds: Double) -> String {
    let s = seconds.isFinite ? Int(max(0, seconds)) : 0
    return s >= 3600 ? String(format: "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60) : String(format: "%d:%02d", s / 60, s % 60)
}

/// A song's or a list's address for others.
func shareLink(_ id: String, path: String = "watch?v=") -> URL {
    let radio = "bc:radio:"
    let text: String = if id.hasPrefix(radio) {
        "https://bandcamp.com/?show=" + String(id.dropFirst(radio.count))
    } else if isBandcamp(id: id) {
        String(id.dropFirst(3))
    } else {
        "https://music.youtube.com/\(path)\(id)"
    }
    return URL(string: text) ?? URL(string: "https://music.youtube.com")!
}

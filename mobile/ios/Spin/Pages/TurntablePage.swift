import SwiftUI

/// The turntable, and the rack its records come from: under it, or beside it where there's
/// room.
struct TurntablePage: View {
    @Environment(\.frame) private var layout

    var body: some View {
        GeometryReader { room in
            if layout.deckAside {
                let share: CGFloat = layout.short ? 1.3 / 2.3 : 1.4 / 2.4
                let left = room.size.width * share - (layout.short ? 12 : layout.gutter)
                HStack(alignment: .top, spacing: 0) {
                    VStack(spacing: 10) {
                        // What's under the deck keeps its room.
                        Deck(room: CGSize(width: left, height: layout.short ? room.size.height - 6 : min(room.size.height - 76, layout.height * 0.66)), upright: false)
                        if !layout.short { OnDeck() }
                    }
                    .frame(width: left)
                    .padding(.leading, layout.short ? 12 : layout.gutter)
                    Rack()
                }
            } else {
                VStack(spacing: 0) {
                    Deck(room: CGSize(width: room.size.width - 24, height: layout.height * (layout.height < 700 ? 0.5 : 0.54)), upright: true)
                    OnDeck().padding(.leading, 16).padding(.trailing, 12).padding(.top, 8)
                    Rack()
                }
                .frame(width: room.size.width)
            }
        }
        .navigationTitle(tr("nav_turntable"))
        .navigationBarTitleDisplayMode(.inline)
        .toolbar(layout.short ? .hidden : .automatic, for: .navigationBar)
    }
}

/// The record that's on, or what to do next.
private struct OnDeck: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @State private var kept = false

    var body: some View {
        let table = model.turntable!
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                if let record = table.record {
                    Text(record.title).font(.name).foregroundStyle(palette.ink)
                    Text(detail(record, table)).font(.detail).foregroundStyle(palette.dim)
                } else {
                    Text(tr("deck_pick")).font(.subheadline).foregroundStyle(palette.dim)
                }
            }
            .lineLimit(1)
            Spacer(minLength: 0)
            if let record = table.record {
                IconButton(kept ? "checkmark" : "plus", tr(kept ? "deck_remove" : "deck_add"), fill: palette.raised) { kept = model.core.toggleCollection(record: record) }
                    .onChange(of: record, initial: true) { _, record in kept = model.core.inCollection(target: record.target) }
            }
        }
        .frame(height: 54)
    }

    private func detail(_ record: Tile, _ table: Turntable) -> String {
        if !table.motor { return tr(table.down ? "deck_hint_motor" : "deck_hint_start") }
        if !table.down { return tr("deck_hint_arm") }
        return [record.subtitle, tr(record.sevenInch ? "deck_size_7" : "deck_size_12")].filter { !$0.isEmpty }.joined(separator: ", ")
    }
}

private struct Rack: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout
    @State private var query = ""
    @State private var found: [Tile]?
    @State private var collection: [Tile] = []
    @FocusState private var typing: Bool

    var body: some View {
        let bandcamp = model.settings.bandcamp
        ScrollView(showsIndicators: false) {
            LazyVStack(alignment: .leading, spacing: 4) {
                field
                if let found {
                    Bin(title: tr("albums"), records: found)
                } else {
                    if !collection.isEmpty { Bin(title: tr("deck_collection"), records: collection) }
                    Loading(bandcamp ? "rack:bandcamp" : "rack") {
                        bandcamp
                            ? [RackBin(title: tr("source_bandcamp"), records: try await model.core.bandcamp(list: .discover(format: .vinyl), next: nil).tiles)]
                            : try await model.core.rack()
                    } content: { bins in
                        ForEach(bins.wrappedValue, id: \.title) { Bin(title: $0.title, records: $0.records) }
                    }
                }
            }
            .padding(.bottom, 14)
        }
        .scrollDismissesKeyboard(.immediately)
        .onAppear { collection = model.core.collection() }
        .onChange(of: model.turntable.record) { collection = model.core.collection() }
        .task(id: "\(query) \(bandcamp)") {
            let text = query.trimmingCharacters(in: .whitespaces)
            guard !text.isEmpty else { return found = nil }
            try? await Task.sleep(for: .milliseconds(350))
            if Task.isCancelled { return }
            do {
                let tiles = bandcamp
                    ? try await model.core.bandcamp(list: .search(query: text), next: nil).tiles
                    : try await model.core.search(query: text, kind: .albums, next: nil).tiles
                if !Task.isCancelled { found = tiles }
            } catch {
                if !Task.isCancelled { model.say(error) }
            }
        }
    }

    private var field: some View {
        HStack(spacing: 10) {
            Image(systemName: "magnifyingglass").foregroundStyle(palette.dim)
            TextField(tr("deck_search"), text: $query)
                .focused($typing)
                .submitLabel(.search)
                .autocorrectionDisabled()
                .foregroundStyle(palette.ink)
            if !query.isEmpty {
                IconButton("xmark.circle.fill", tr("close"), tint: palette.dim, symbol: 17) {
                    query = ""
                    typing = false
                }
            }
        }
        .font(.subheadline)
        .padding(.leading, 14)
        .frame(minHeight: 44)
        .background(palette.raised, in: .capsule)
        .padding(.horizontal, layout.gutter)
        .padding(.vertical, 6)
    }
}

/// A row of sleeves: a tap puts the record on.
private struct Bin: View {
    let title: String
    let records: [Tile]
    @Environment(Model.self) private var model
    @Environment(\.frame) private var layout

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            ShelfTitle(title)
            ScrollView(.horizontal, showsIndicators: false) {
                LazyHStack(spacing: 10) {
                    ForEach(Array(records.enumerated()), id: \.offset) { _, record in
                        if case .album = record.target {
                            Button { model.turntable.putOn(record) } label: {
                                Cover(record.artwork, radius: 5)
                                    .overlay(alignment: .bottomTrailing) {
                                        Text(verbatim: record.sevenInch ? "7″" : "12″")
                                            .font(.caption2.weight(.semibold))
                                            .foregroundStyle(.white)
                                            .padding(.horizontal, 5)
                                            .padding(.vertical, 2)
                                            .background(.black.opacity(0.65), in: .rect(cornerRadius: 4))
                                            .padding(4)
                                    }
                                    .frame(width: layout.sleeve)
                            }
                            .buttonStyle(.plain)
                            .accessibilityLabel("\(record.title), \(record.subtitle)")
                            .accessibilityHint(tr("deck_put_on"))
                        }
                    }
                }
                .padding(.horizontal, layout.gutter)
            }
            .frame(height: layout.sleeve)
        }
    }
}

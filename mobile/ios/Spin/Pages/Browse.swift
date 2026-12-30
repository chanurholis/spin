import SwiftUI

extension View {
    /// The buttons at a tab's first page: the other side of the app, and the account.
    func tabTools() -> some View {
        toolbar {
            ToolbarItemGroup(placement: .topBarTrailing) {
                SourceSwitch()
                AccountButton()
            }
        }
    }
}

/// Which side of the app shows, as a button that goes to the other.
struct SourceSwitch: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        let bandcamp = model.settings.bandcamp
        Button {
            model.settings.bandcamp.toggle()
            model.nav.paths[model.nav.tab] = []
        } label: {
            ZStack {
                if bandcamp {
                    Circle().fill(palette.raised)
                    Path { path in
                        path.addLines([CGPoint(x: 10.5, y: 10), CGPoint(x: 23.5, y: 10), CGPoint(x: 18.5, y: 19), CGPoint(x: 5.5, y: 19)])
                        path.closeSubpath()
                    }
                    .fill(palette.bandcamp)
                } else {
                    Circle().fill(Color(hex: 0xFF0033))
                    Image(systemName: "play.fill").font(.system(size: 12)).foregroundStyle(.white).offset(x: 1)
                }
            }
            .frame(width: 29, height: 29)
        }
        .accessibilityLabel(tr("switch_source", tr(bandcamp ? "source_youtube" : "source_bandcamp")))
    }
}

struct AccountButton: View {
    @Environment(Model.self) private var model

    var body: some View {
        Button { model.nav.open(.settings) } label: {
            if let photo = model.account.info?.photo {
                Cover(photo, round: true).frame(width: 29)
            } else {
                Image(systemName: "person.crop.circle").font(.system(size: 22))
            }
        }
        .accessibilityLabel(tr("settings_account"))
    }
}

struct HomePage: View {
    @Environment(Model.self) private var model

    var body: some View {
        Group {
            if model.settings.bandcamp { BandcampHome() } else { YouTubeHome() }
        }
        .navigationTitle(tr(model.settings.bandcamp ? "source_bandcamp" : "nav_home"))
        .tabTools()
    }
}

private struct YouTubeHome: View {
    @Environment(Model.self) private var model
    @State private var picked: String?

    var body: some View {
        let videos = model.settings.videos
        ScrollView {
            Loading("home:\(picked ?? ""):\(videos)") {
                try await model.core.home(params: picked, videos: videos)
            } content: { feed in
                let now = feed.wrappedValue
                LazyVStack(alignment: .leading, spacing: 10) {
                    if !now.chips.isEmpty {
                        Chips(chips: now.chips.map { chip in
                            Chip(id: chip.title, text: chip.title, on: chip.selected || chip.params != nil && chip.params == picked) {
                                picked = picked == chip.params ? nil : chip.params
                            }
                        })
                    }
                    ForEach(Array(now.shelves.enumerated()), id: \.offset) { ShelfView(shelf: $1) }
                    MoreAtEnd(next: now.next) {
                        let more = try? await model.core.homeMore(next: now.next ?? "", videos: videos)
                        feed.wrappedValue = HomeFeed(chips: now.chips, shelves: now.shelves + (more?.shelves ?? []), next: more?.next)
                    }
                }
                .padding(.bottom, 24)
            }
        }
    }
}

private struct BandcampHome: View {
    @State private var format: BandcampFormat? = .all

    var body: some View {
        let formats: [(BandcampFormat, String)] = [(.all, "bandcamp_all"), (.digital, "bandcamp_digital"), (.vinyl, "bandcamp_vinyl"), (.cd, "bandcamp_cd"), (.cassette, "bandcamp_cassette")]
        ScrollView {
            Chips(chips: formats.map { each in
                Chip(id: each.1, text: tr(each.1), on: format == each.0) { format = each.0 }
            } + [Chip(id: "radio", text: tr("bandcamp_radio"), on: format == nil) { format = nil }])
            BandcampTiles(list: format.map { .discover(format: $0) } ?? .radio)
        }
    }
}

/// A Bandcamp list: a page at a time, for as long as it's scrolled.
struct BandcampTiles: View {
    let list: BandcampList
    @Environment(Model.self) private var model

    var body: some View {
        Loading("bandcamp:\(list)") {
            try await model.core.bandcamp(list: list, next: nil)
        } content: { page in
            let now = page.wrappedValue
            LazyVStack(spacing: 0) {
                if now.tiles.isEmpty { NoticeView(text: tr("empty")) }
                TileGrid(tiles: now.tiles).padding(.top, 8)
                MoreAtEnd(next: now.next) {
                    let more = try? await model.core.bandcamp(list: list, next: now.next)
                    page.wrappedValue = TilePage(title: now.title, tiles: now.tiles + (more?.tiles ?? []), next: more?.next)
                }
            }
            .padding(.bottom, 24)
        }
    }
}

/// The moods, a colored edge each.
struct Moods: View {
    let shelves: [MoodShelf]
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        ForEach(shelves, id: \.title) { shelf in
            VStack(alignment: .leading, spacing: 8) {
                ShelfTitle(shelf.title)
                LazyVGrid(columns: [GridItem(.adaptive(minimum: layout.card), spacing: 10)], spacing: 10) {
                    ForEach(shelf.moods, id: \.params) { mood in
                        Button { model.nav.open(.mood(title: mood.title, params: mood.params)) } label: {
                            Text(mood.title)
                                .font(.name)
                                .foregroundStyle(palette.ink)
                                .lineLimit(2)
                                .padding(.leading, 18)
                                .padding(.trailing, 10)
                                .frame(maxWidth: .infinity, minHeight: 54, alignment: .leading)
                                .background(alignment: .leading) { Color(hex: mood.color).frame(width: 6) }
                                .background(palette.surface)
                                .clipShape(.rect(cornerRadius: 10))
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.horizontal, layout.gutter)
            }
        }
    }
}

/// A page of shelves: a mood's, or what's related to a song.
struct ShelvesPage: View {
    let key: String
    let title: String
    let load: () async throws -> [Shelf]

    var body: some View {
        ScrollView {
            Loading(key, load: load) { shelves in
                LazyVStack(alignment: .leading, spacing: 10) {
                    ForEach(Array(shelves.wrappedValue.enumerated()), id: \.offset) { ShelfView(shelf: $1) }
                }
                .padding(.bottom, 24)
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

struct ReleasesPage: View {
    let artist: NamedLink
    let title: String
    let from: ReleaseSource
    @Environment(Model.self) private var model

    var body: some View {
        ScrollView {
            Loading("releases:\(from)") {
                try await model.core.artistReleases(artist: artist, from: from)
            } content: { shelf in
                let now = shelf.wrappedValue
                LazyVStack(spacing: 0) {
                    TileGrid(tiles: now.tiles)
                    MoreAtEnd(next: now.more?.next) {
                        guard let source = now.more else { return }
                        let more = try? await model.core.artistReleases(artist: artist, from: source)
                        shelf.wrappedValue = ReleaseShelf(title: now.title, tiles: now.tiles + (more?.tiles ?? []), more: more?.more)
                    }
                }
                .padding(.vertical, 16)
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
    }
}

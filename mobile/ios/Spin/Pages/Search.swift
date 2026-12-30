import SwiftUI

/// Search, and to explore while nothing is searched for.
struct SearchPageView: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout
    @State private var typed = ""
    @State private var query = ""
    @FocusState private var typing: Bool

    var body: some View {
        let bandcamp = model.settings.bandcamp
        VStack(spacing: 0) {
            field(bandcamp)
            Group {
                if typing, !bandcamp {
                    Hints(typed: typed, search: search)
                } else if query.isEmpty {
                    if bandcamp { Genres() } else { Explore() }
                } else if bandcamp {
                    ScrollView { BandcampTiles(list: .search(query: query)) }
                } else {
                    Results(query: query, search: search).id(query)
                }
            }
            .frame(maxHeight: .infinity)
        }
        .navigationTitle(tr("nav_search"))
        .navigationBarTitleDisplayMode(.inline)
        .tabTools()
    }

    private func search(_ text: String) {
        typed = text
        query = text.trimmingCharacters(in: .whitespacesAndNewlines)
        typing = false
    }

    private func field(_ bandcamp: Bool) -> some View {
        HStack(spacing: 10) {
            HStack(spacing: 10) {
                Image(systemName: "magnifyingglass").foregroundStyle(palette.dim)
                TextField(tr(bandcamp ? "search_hint_bandcamp" : "search_hint"), text: $typed)
                    .focused($typing)
                    .submitLabel(.search)
                    .autocorrectionDisabled()
                    .onSubmit { search(typed) }
                    .foregroundStyle(palette.ink)
                if typed.isEmpty {
                    IconButton("mic", tr("recognize"), tint: palette.dim, symbol: 17) { model.nav.sheet = .recognize }
                } else {
                    IconButton("xmark.circle.fill", tr("close"), tint: palette.dim, symbol: 17) {
                        typed = ""
                        query = ""
                    }
                }
            }
            .font(.subheadline)
            .padding(.leading, 14)
            .frame(minHeight: 44)
            .background(palette.raised, in: .capsule)
            if typing {
                Button(tr("cancel")) {
                    typed = query
                    typing = false
                }
                .font(.name)
                .frame(minHeight: 44)
            }
        }
        .padding(.horizontal, layout.gutter)
        .padding(.vertical, 6)
        .animation(.snappy(duration: 0.2), value: typing)
    }
}

private struct Hints: View {
    let typed: String
    let search: (String) -> Void
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout
    @State private var found: SearchHints?

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(found?.hints ?? [], id: \.text) { hint in
                    Button { search(hint.text) } label: {
                        HStack(spacing: 14) {
                            Image(systemName: hint.past ? "clock.arrow.circlepath" : "magnifyingglass").foregroundStyle(palette.dim).frame(width: 22)
                            Text(hint.text).font(.subheadline).foregroundStyle(palette.ink).lineLimit(1)
                            Spacer(minLength: 0)
                        }
                        .padding(.horizontal, layout.gutter)
                        .frame(minHeight: 48)
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                }
                ForEach(Array((found?.tiles ?? []).enumerated()), id: \.offset) { TileLine(tile: $1) }
            }
        }
        .scrollDismissesKeyboard(.immediately)
        .task(id: typed) {
            // Not for every letter of a word typed quickly.
            try? await Task.sleep(for: .milliseconds(180))
            if Task.isCancelled { return }
            if let new = try? await model.core.searchHints(input: typed), !Task.isCancelled { found = new }
        }
    }
}

/// A tile as a row: a hint, the top result.
private struct TileLine: View {
    let tile: Tile
    var big = false
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        Button {
            if case .song(let track) = tile.target { model.playback.playRadio(track) } else { model.nav.open(tile.target) }
        } label: {
            HStack(spacing: 14) {
                Cover(tile.artwork, round: tile.round).frame(width: big ? 84 : 46)
                VStack(alignment: .leading, spacing: 2) {
                    Text(tile.title).font(big ? .shelf : .name).foregroundStyle(palette.ink)
                    Text(tile.subtitle).font(.detail).foregroundStyle(palette.dim)
                }
                .lineLimit(1)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, layout.gutter)
            .padding(.vertical, 7)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
    }
}

private struct Explore: View {
    @Environment(Model.self) private var model

    var body: some View {
        ScrollView {
            Loading("explore") {
                try await model.core.explore()
            } content: { page in
                let explore = page.wrappedValue
                LazyVStack(alignment: .leading, spacing: 10) {
                    if !explore.newAlbums.isEmpty {
                        ShelfTitle(tr("explore_new"))
                        TileRow(tiles: Array(explore.newAlbums.prefix(30)))
                    }
                    Moods(shelves: explore.moods)
                    if !explore.charts.isEmpty {
                        ShelfTitle(tr("explore_charts"))
                        TileRow(tiles: explore.charts)
                    }
                    if !explore.top.isEmpty {
                        ShelfTitle(tr("artist_top"))
                        SongColumns(tracks: explore.top)
                    }
                }
                .padding(.bottom, 24)
            }
        }
    }
}

private struct Genres: View {
    private static let all = bandcampGenres()
    @State private var picked = Genres.all.first?.code ?? ""

    var body: some View {
        ScrollView {
            Chips(chips: Self.all.map { genre in Chip(id: genre.code, text: genre.name, on: genre.code == picked) { picked = genre.code } })
            BandcampTiles(list: .genre(tag: picked))
        }
    }
}

private struct Results: View {
    let query: String
    let search: (String) -> Void
    @State private var kind: SearchKind?

    var body: some View {
        let kinds: [(SearchKind, String)] = [(.songs, "songs"), (.albums, "albums"), (.artists, "artists"), (.playlists, "playlists"), (.videos, "videos")]
        VStack(spacing: 0) {
            Chips(chips: [Chip(id: "all", text: tr("all"), on: kind == nil) { kind = nil }] + kinds.map { each in
                Chip(id: each.1, text: tr(each.1), on: kind == each.0) { kind = each.0 }
            })
            if let kind {
                OneKind(query: query, kind: kind).id(kind)
            } else {
                Overview(query: query, search: search) { kind = $0 }
            }
        }
    }
}

private struct Overview: View {
    let query: String
    let search: (String) -> Void
    let show: (SearchKind) -> Void
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        ScrollView {
            Loading("search:\(query)") {
                try await model.core.searchOverview(query: query)
            } content: { page in
                let found = page.wrappedValue
                LazyVStack(alignment: .leading, spacing: 4) {
                    if let instead = found.showingFor {
                        Text(tr("search_showing_for", instead)).font(.detail).foregroundStyle(palette.dim).padding(.horizontal, layout.gutter)
                    }
                    if let better = found.didYouMean {
                        Button(tr("search_did_you_mean", better)) { search(better) }.font(.name).padding(.horizontal, layout.gutter).frame(minHeight: 44)
                    }
                    if found.top == nil, found.songs.isEmpty, found.albums.isEmpty, found.artists.isEmpty, found.playlists.isEmpty {
                        NoticeView(text: tr("search_none", query), icon: "magnifyingglass")
                    }
                    if let top = found.top {
                        ShelfTitle(tr("search_top"))
                        TileLine(tile: top, big: true)
                    }
                    if !found.songs.isEmpty {
                        ShelfTitle(tr("songs")) { show(.songs) }
                        ForEach(found.songs.prefix(5), id: \.id) { track in SongRow(track: track) { model.playback.playRadio(track) } }
                    }
                    tiles("albums", found.albums, .albums)
                    tiles("artists", found.artists, .artists)
                    tiles("playlists", found.playlists, .playlists)
                }
                .padding(.bottom, 24)
            }
        }
    }

    @ViewBuilder
    private func tiles(_ title: String, _ tiles: [Tile], _ kind: SearchKind) -> some View {
        if !tiles.isEmpty {
            ShelfTitle(tr(title)) { show(kind) }
            TileRow(tiles: tiles)
        }
    }
}

private struct OneKind: View {
    let query: String
    let kind: SearchKind
    @Environment(Model.self) private var model

    var body: some View {
        ScrollView {
            Loading("search:\(kind):\(query)") {
                try await model.core.search(query: query, kind: kind, next: nil)
            } content: { page in
                let now = page.wrappedValue
                LazyVStack(spacing: 0) {
                    if now.tracks.isEmpty, now.tiles.isEmpty { NoticeView(text: tr("search_none", query), icon: "magnifyingglass") }
                    ForEach(Array(now.tracks.enumerated()), id: \.offset) { _, track in SongRow(track: track) { model.playback.playRadio(track) } }
                    ForEach(Array(now.tiles.enumerated()), id: \.offset) { TileLine(tile: $1) }
                    MoreAtEnd(next: now.next) {
                        let more = try? await model.core.search(query: query, kind: kind, next: now.next)
                        page.wrappedValue = SearchPage(tracks: now.tracks + (more?.tracks ?? []), tiles: now.tiles + (more?.tiles ?? []), next: more?.next)
                    }
                }
                .padding(.bottom, 24)
            }
        }
    }
}

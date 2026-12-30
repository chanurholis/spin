import SwiftUI

/// An album's or a playlist's page.
struct ListPageView: View {
    let id: String
    let isAlbum: Bool
    @Environment(Model.self) private var model

    var body: some View {
        ScrollView {
            Loading("list:\(id)") {
                isAlbum ? try await model.core.album(id: id) : try await model.core.playlist(id: id)
            } content: { page in
                let list = page.wrappedValue
                let songs = list.rows.map(\.track)
                LazyVStack(spacing: 0) {
                    Hero(list: list) { await all(page) }
                    if songs.isEmpty { NoticeView(text: tr("empty")) }
                    ForEach(Array(list.rows.enumerated()), id: \.offset) { i, row in
                        SongRow(
                            track: row.track,
                            number: list.isAlbum ? row.track.number.map(Int.init) ?? i + 1 : nil,
                            detail: detail(row.track, in: list),
                            row: row,
                            playlist: list.owned ? list.id : nil
                        ) { model.playback.playAll(songs, at: i, source: id) }
                    }
                    MoreAtEnd(next: list.next) { await more(page) }
                }
                .padding(.bottom, 24)
            }
        }
        .navigationBarTitleDisplayMode(.inline)
    }

    /// An album's songs don't say its artist again.
    private func detail(_ track: Track, in list: TrackList) -> String? {
        guard list.isAlbum, track.artistLine == list.artists.map(\.name).joined(separator: ", ") else { return nil }
        return track.duration.map { clock(Double($0)) } ?? ""
    }

    private func more(_ page: Binding<TrackList>) async {
        var list = page.wrappedValue
        guard let next = list.next else { return }
        let more = try? await model.core.playlistMore(next: next)
        // Asked for twice, by the scrolling and by "Shuffle".
        guard page.wrappedValue.next == next else { return }
        list.rows += more?.rows ?? []
        list.next = more?.next
        page.wrappedValue = list
    }

    /// The whole list, with what wasn't scrolled to yet.
    private func all(_ page: Binding<TrackList>) async -> [Track] {
        while page.wrappedValue.next != nil { await more(page) }
        return page.wrappedValue.rows.map(\.track)
    }
}

/// The cover, the names and what can be done with the whole of it.
private struct Hero: View {
    let list: TrackList
    let all: () async -> [Track]
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout
    @State private var whole = false
    @State private var saved = false
    @State private var deleting = false

    var body: some View {
        Group {
            if layout.compact {
                VStack(spacing: 14) {
                    cover.frame(width: min(layout.width * 0.62, 260))
                    words(.center)
                    actions(.center)
                }
            } else {
                HStack(alignment: .bottom, spacing: 24) {
                    cover.frame(width: layout.short ? 140 : 200)
                    VStack(alignment: .leading, spacing: 12) {
                        words(.leading)
                        actions(.leading)
                    }
                }
            }
        }
        .padding(.horizontal, layout.gutter)
        .padding(.bottom, 14)
        .confirmationDialog(tr("playlist_delete_ask", list.title), isPresented: $deleting, titleVisibility: .visible) {
            Button(tr("delete"), role: .destructive) {
                model.attempt {
                    try await model.core.deletePlaylist(playlist: list.id)
                    model.nav.back()
                    model.account.changed()
                    model.say(tr("playlist_deleted"))
                }
            }
        }
    }

    private var cover: some View {
        Cover(list.artwork.large ?? list.artwork.medium, boxed: list.artwork.boxed).shadow(color: .black.opacity(0.3), radius: 14, y: 6)
    }

    private func words(_ side: HorizontalAlignment) -> some View {
        VStack(alignment: side, spacing: 4) {
            Text(list.title).font(.hero).foregroundStyle(palette.ink).accessibilityAddTraits(.isHeader)
            let names = list.subtitle.isEmpty ? list.artists.map(\.name).joined(separator: ", ") : list.subtitle
            if let artist = list.artists.lazy.compactMap(\.id).first {
                Button(names) { model.nav.open(.artist(artist)) }.buttonStyle(.plain).font(.subheadline)
            } else {
                Text(names).font(.subheadline)
            }
            if let count = list.count { Text(tr("song_count", "\(count)")).font(.detail) }
            if let about = list.description, !about.isEmpty {
                Text(about).font(.detail).lineLimit(whole ? nil : 2).padding(.top, 4).onTapGesture { whole.toggle() }
            }
        }
        .foregroundStyle(palette.dim)
        .multilineTextAlignment(side == .center ? .center : .leading)
        .frame(maxWidth: .infinity, alignment: side == .center ? .center : .leading)
    }

    private func actions(_ side: HorizontalAlignment) -> some View {
        let songs = list.rows.map(\.track)
        let down = !songs.isEmpty && songs.allSatisfy { model.downloads.has($0.id) }
        return Flow(alignment: side) {
            Pill(tr("play"), icon: "play.fill", main: true) { model.playback.playAll(songs, source: list.id) }.disabled(songs.isEmpty)
            if list.isAlbum {
                Pill(tr("deck_put_on"), icon: "opticaldisc") {
                    model.nav.go(.turntable)
                    model.turntable.putOn(Tile(title: list.title, subtitle: list.subtitle, artwork: list.artwork, round: false, sevenInch: list.sevenInch, target: .album(id: list.id)))
                }
            }
            button("shuffle", "shuffle") { withAll { model.playback.playAll($0, source: list.id, shuffle: true) } }
            button(down ? "checkmark.circle" : "arrow.down.circle", down ? "downloaded" : "download") { withAll { model.downloads.add($0) } }.disabled(down)
            button("text.line.last.and.arrowtriangle.forward", "add_to_queue") { withAll { model.playback.addToQueue($0) } }
            if let id = list.saveId, model.account.signedIn, !list.owned {
                button(saved ? "checkmark" : "plus", saved ? "library_unsave" : "library_save") { save(id) }
            }
            ShareLink(item: shareLink(list.isAlbum ? list.id : list.id.replacingOccurrences(of: "VL", with: "", options: .anchored), path: list.isAlbum ? "browse/" : "playlist?list=")) {
                Image(systemName: "square.and.arrow.up").font(.system(size: 18, weight: .medium)).foregroundStyle(palette.ink).frame(width: 46, height: 46).background(palette.raised, in: .circle)
            }
            .accessibilityLabel(tr("share"))
            if list.owned { button("trash", "playlist_delete") { deleting = true } }
        }
    }

    private func button(_ icon: String, _ label: String, action: @escaping () -> Void) -> some View {
        IconButton(icon, tr(label), fill: palette.raised, size: 46, symbol: 18, action: action)
    }

    private func withAll(_ then: @escaping ([Track]) -> Void) {
        Task { then(await all()) }
    }

    private func save(_ id: String) {
        let on = !saved
        saved = on
        Task {
            do {
                try await model.core.saveToLibrary(saveId: id, on: on)
                for kind in [LibraryKind.playlists, .albums, .artists] { model.forget("library:\(kind)") }
                model.say(tr(on ? "library_saved" : "library_removed"))
            } catch {
                saved = !on
                model.say(error)
            }
        }
    }
}

struct LibraryPage: View {
    @Environment(Model.self) private var model
    @Environment(\.frame) private var layout
    @State private var kind = LibraryKind.playlists
    @State private var naming = false

    var body: some View {
        let nav = model.nav
        let signedIn = model.account.signedIn
        ScrollView {
            LazyVStack(spacing: 10) {
                SettingCard {
                    if signedIn {
                        SettingRow(tr("library_liked"), icon: "heart") { nav.open(.playlist(likedMusic())) }
                        SettingRow(tr("songs"), icon: "music.note") { nav.open(.playlist(librarySongs())) }
                    }
                    SettingRow(tr("library_downloads"), icon: "arrow.down.circle") { nav.open(.downloads) }
                    SettingRow(tr("library_history"), icon: "clock.arrow.circlepath") { nav.open(.history) }
                    SettingRow(tr("deck_collection"), icon: "opticaldisc") { nav.open(.collection) }
                }
                if signedIn {
                    let kinds: [(LibraryKind, String)] = [(.playlists, "playlists"), (.albums, "albums"), (.artists, "artists")]
                    Chips(chips: kinds.map { each in Chip(id: each.1, text: tr(each.1), on: kind == each.0) { kind = each.0 } })
                    Loading("library:\(kind)") {
                        try await model.core.library(kind: kind)
                    } content: { tiles in
                        if tiles.wrappedValue.isEmpty { NoticeView(text: tr("empty"), icon: "square.stack") } else { TileGrid(tiles: tiles.wrappedValue) }
                    }
                } else {
                    NoticeView(text: tr("library_sign_in"), icon: "square.stack", action: (tr("sign_in"), { nav.sheet = .signIn }))
                }
            }
            .padding(.vertical, 8)
        }
        .navigationTitle(tr("nav_library"))
        .toolbar {
            ToolbarItemGroup(placement: .topBarTrailing) {
                if signedIn { Button(tr("playlist_new"), systemImage: "plus") { naming = true } }
                AccountButton()
            }
        }
        .newPlaylist($naming) { name in
            model.attempt {
                let id = try await model.core.createPlaylist(title: name, songs: [])
                model.account.changed()
                nav.open(.playlist(id))
            }
        }
    }
}

struct DownloadsPage: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        let downloads = model.downloads!
        let done = downloads.done
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 0) {
                if downloads.all.isEmpty { NoticeView(text: tr("downloads_empty"), icon: "arrow.down.circle") }
                if !done.isEmpty {
                    HStack(spacing: 8) {
                        Pill(tr("play"), icon: "play.fill", main: true) { model.playback.playAll(done) }
                        Pill(tr("shuffle"), icon: "shuffle") { model.playback.playAll(done, shuffle: true) }
                    }
                    .padding(.horizontal, layout.gutter)
                    .padding(.vertical, 8)
                }
                ForEach(downloads.all, id: \.track.id) { download in
                    SongRow(track: download.track, detail: detail(download)) {
                        if let at = done.firstIndex(of: download.track) { model.playback.playAll(done, at: at) }
                    } end: {
                        if download.state == .failed { IconButton("arrow.clockwise", tr("retry"), tint: palette.dim) { downloads.add([download.track]) } }
                        IconButton("trash", tr("remove_download"), tint: palette.dim) { downloads.remove(download.track.id) }
                    }
                }
            }
            .padding(.bottom, 24)
        }
        .navigationTitle(tr("library_downloads"))
        .navigationBarTitleDisplayMode(.inline)
    }

    private func detail(_ download: Download) -> String? {
        switch download.state {
        case .waiting: tr("download_waiting")
        case .running: "\(tr("downloading")) \(Int(download.progress * 100))%"
        case .failed: download.reason ?? tr("download_failed")
        case .done: nil
        }
    }
}

/// The account's history, or this phone's own while signed out.
struct HistoryPage: View {
    @Environment(Model.self) private var model
    @State private var songs: [Track]?
    @State private var problem: Error?
    @State private var round = 0

    var body: some View {
        let signedIn = model.account.signedIn
        ScrollView {
            if let songs {
                LazyVStack(spacing: 0) {
                    if songs.isEmpty { NoticeView(text: tr("history_empty"), icon: "clock.arrow.circlepath") }
                    ForEach(Array(songs.enumerated()), id: \.offset) { i, track in SongRow(track: track) { model.playback.playAll(songs, at: i) } }
                }
                .padding(.bottom, 24)
            } else if let problem {
                Problem(problem: problem) { round += 1 }
            } else {
                Spinner()
            }
        }
        .navigationTitle(tr("library_history"))
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            if !signedIn, songs?.isEmpty == false {
                Button(tr("history_clear"), systemImage: "trash") {
                    model.core.clearLocalHistory()
                    songs = []
                }
            }
        }
        // Not kept from one visit to the next: it's another list after every song.
        .task(id: "\(signedIn) \(round)") {
            problem = nil
            do { songs = signedIn ? try await model.core.history() : model.core.localHistory() } catch { problem = error }
        }
    }
}

struct CollectionPage: View {
    @Environment(Model.self) private var model
    @State private var records: [Tile] = []

    var body: some View {
        ScrollView {
            if records.isEmpty { NoticeView(text: tr("deck_collection_empty"), icon: "opticaldisc") }
            TileGrid(tiles: records).padding(.vertical, 12)
        }
        .navigationTitle(tr("deck_collection"))
        .navigationBarTitleDisplayMode(.inline)
        .onAppear { records = model.core.collection() }
    }
}

import SwiftUI

enum AppTab: Hashable, CaseIterable {
    case home, search, turntable, library

    var icon: String {
        switch self {
        case .home: "house.fill"
        case .search: "magnifyingglass"
        case .turntable: "opticaldisc.fill"
        case .library: "square.stack.fill"
        }
    }

    var title: String {
        switch self {
        case .home: tr("nav_home")
        case .search: tr("nav_search")
        case .turntable: tr("nav_turntable")
        case .library: tr("nav_library")
        }
    }
}

enum Page: Hashable {
    case album(String)
    case playlist(String)
    case artist(String)
    case releases(artist: NamedLink, title: String, from: ReleaseSource)
    case mood(title: String, params: String)
    case related(String)
    case downloads, history, collection, together, settings
}

enum Sheet: Hashable, Identifiable {
    case addTo([String])
    case recognize
    case signIn

    var id: Self { self }
}

enum Panel: Hashable { case art, lyrics, queue }

/// Which page shows: a stack of them for each tab.
@MainActor
@Observable
final class Nav {
    private(set) var tab = AppTab.home
    var paths: [AppTab: [Page]] = [:]
    var player: Panel?
    var sheet: Sheet?

    var page: Page? { paths[tab]?.last }

    /// A tab; again, its first page.
    func go(_ to: AppTab) {
        if to == tab, player == nil { paths[to] = [] }
        tab = to
        player = nil
    }

    func open(_ page: Page) {
        player = nil
        sheet = nil
        if self.page != page { paths[tab, default: []].append(page) }
    }

    func back() {
        if paths[tab]?.isEmpty == false { paths[tab]?.removeLast() }
    }

    /// What a tile's tap opens; a song plays, so that's the caller's.
    func open(_ target: TileTarget) {
        switch target {
        case .album(let id): open(.album(id))
        case .playlist(let id): open(.playlist(id))
        case .artist(let id): open(.artist(id))
        case .song: break
        }
    }
}

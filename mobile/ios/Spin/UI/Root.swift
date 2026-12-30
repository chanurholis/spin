import SwiftUI

/// The whole window: the pages, what moves between them, the mini player, and the player
/// over it all.
struct Root: View {
    @Environment(Model.self) private var model
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        @Bindable var nav = model.nav
        let palette = scheme == .dark ? Palette.dark : Palette.light
        GeometryReader { room in
            let insets = room.safeAreaInsets
            let layout = AppFrame(width: room.size.width + insets.leading + insets.trailing, height: room.size.height + insets.top + insets.bottom)
            ZStack {
                palette.ground.ignoresSafeArea()
                if layout.compact {
                    VStack(spacing: 0) {
                        Pages()
                        MiniPlayer().padding(.horizontal, 8).padding(.bottom, 6)
                        TabBar()
                    }
                } else {
                    HStack(spacing: 0) {
                        SideBar()
                        VStack(spacing: 0) {
                            Pages()
                            MiniPlayer().padding(.horizontal, 12).padding(.bottom, layout.short ? 4 : 12)
                        }
                    }
                }
                if let panel = nav.player {
                    NowPlaying(panel: panel)
                        .environment(\.palette, .player)
                        .environment(\.colorScheme, .dark)
                        .transition(.move(edge: .bottom))
                        .zIndex(1)
                }
                if let notice = model.notice { NoticeBubble(text: notice).zIndex(2) }
            }
            .animation(.snappy(duration: 0.35), value: nav.player == nil)
            .animation(.easeOut(duration: 0.2), value: model.notice)
            .environment(\.frame, layout)
        }
        // The bars stay where they are under the keyboard.
        .ignoresSafeArea(.keyboard)
        .environment(\.palette, palette)
        .tint(palette.redText)
        .sheet(item: $nav.sheet) { sheet in
            Group {
                switch sheet {
                case .addTo(let songs): AddToSheet(songs: songs)
                case .recognize: RecognizeSheet().presentationDetents([.medium])
                case .signIn: SignInSheet()
                }
            }
            .environment(\.palette, palette)
            .tint(palette.redText)
        }
    }
}

private struct NoticeBubble: View {
    let text: String
    @Environment(\.palette) private var palette

    var body: some View {
        Text(text)
            .font(.name)
            .foregroundStyle(palette.ink)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 18)
            .padding(.vertical, 11)
            .background(.regularMaterial, in: .rect(cornerRadius: 20))
            .shadow(color: .black.opacity(0.2), radius: 12, y: 4)
            .padding(.horizontal, 24)
            .padding(.top, 8)
            .frame(maxWidth: 520, maxHeight: .infinity, alignment: .top)
            .allowsHitTesting(false)
            .transition(.move(edge: .top).combined(with: .opacity))
    }
}

/// Every tab that was opened stays, scrolled to where it was.
private struct Pages: View {
    @Environment(Model.self) private var model
    @State private var opened: Set<AppTab> = [.home]

    var body: some View {
        let nav = model.nav
        ZStack {
            ForEach(AppTab.allCases, id: \.self) { tab in
                if opened.contains(tab) || nav.tab == tab {
                    TabPages(tab: tab)
                        .opacity(nav.tab == tab ? 1 : 0)
                        .allowsHitTesting(nav.tab == tab)
                        .accessibilityHidden(nav.tab != tab)
                }
            }
        }
        .onChange(of: nav.tab) { _, tab in opened.insert(tab) }
    }
}

private struct TabPages: View {
    let tab: AppTab
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        let nav = model.nav
        NavigationStack(path: Binding { nav.paths[tab] ?? [] } set: { nav.paths[tab] = $0 }) {
            Group {
                switch tab {
                case .home: HomePage()
                case .search: SearchPageView()
                case .turntable: TurntablePage()
                case .library: LibraryPage()
                }
            }
            .background(palette.ground)
            .navigationDestination(for: Page.self) { page in
                Group {
                    switch page {
                    case .album(let id): ListPageView(id: id, isAlbum: true)
                    case .playlist(let id): ListPageView(id: id, isAlbum: false)
                    case .artist(let id): ArtistPage(id: id)
                    case .releases(let artist, let title, let from): ReleasesPage(artist: artist, title: title, from: from)
                    case .mood(let title, let params): ShelvesPage(key: "mood:\(params)", title: title) { try await model.core.mood(params: params) }
                    case .related(let song): ShelvesPage(key: "related:\(song)", title: tr("related")) { try await model.core.related(song: song) }
                    case .downloads: DownloadsPage()
                    case .history: HistoryPage()
                    case .collection: CollectionPage()
                    case .together: TogetherPage()
                    case .settings: SettingsPage()
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(palette.ground)
            }
        }
    }
}

private struct TabBar: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        HStack(spacing: 0) {
            ForEach(AppTab.allCases, id: \.self) { TabButton(tab: $0) }
        }
        .padding(.top, 6)
        .background(alignment: .top) { palette.line.frame(height: 0.5) }
        .background { palette.surface.ignoresSafeArea() }
    }
}

private struct TabButton: View {
    let tab: AppTab
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette

    var body: some View {
        let on = model.nav.tab == tab
        Button { model.nav.go(tab) } label: {
            VStack(spacing: 4) {
                Image(systemName: tab.icon).font(.system(size: 21)).frame(height: 26)
                Text(tab.title).font(.caption2.weight(.medium)).lineLimit(1).minimumScaleFactor(0.8)
            }
            .foregroundStyle(on ? palette.redText : palette.dim)
            .frame(maxWidth: .infinity, minHeight: 48)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(on ? .isSelected : [])
    }
}

/// The tabs at the side: names under the symbols, or beside them where there's room.
private struct SideBar: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        VStack(alignment: .leading, spacing: layout.sidebar ? 2 : 10) {
            if layout.sidebar {
                HStack(spacing: 10) {
                    RecordView(url: nil, spinning: false).frame(width: 28)
                    Text(verbatim: "Spin").font(.shelf).foregroundStyle(palette.ink)
                }
                .padding(.leading, 10)
                .padding(.bottom, 18)
                ForEach(AppTab.allCases, id: \.self) { tab in
                    side(tab.icon, tab.title, on: model.nav.tab == tab && model.nav.page != .together && model.nav.page != .settings) { model.nav.go(tab) }
                }
                side("person.2.fill", tr("nav_together"), on: model.nav.page == .together) { model.nav.open(.together) }
                side("gearshape.fill", tr("nav_settings"), on: model.nav.page == .settings) { model.nav.open(.settings) }
                Spacer()
            } else {
                ForEach(AppTab.allCases, id: \.self) { TabButton(tab: $0) }
                if !layout.short { Spacer() }
            }
        }
        .padding(.horizontal, layout.sidebar ? 12 : 4)
        .padding(.vertical, layout.short ? 4 : 16)
        .frame(width: layout.sidebar ? 228 : 84)
        .frame(maxHeight: .infinity)
        .background(alignment: .trailing) { palette.line.frame(width: 0.5).ignoresSafeArea() }
        .background { palette.surface.ignoresSafeArea() }
    }

    private func side(_ icon: String, _ title: String, on: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: 12) {
                Image(systemName: icon).frame(width: 26).foregroundStyle(on ? palette.redText : palette.dim)
                Text(title).font(.subheadline).foregroundStyle(on ? palette.ink : palette.dim).lineLimit(1)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 10)
            .frame(minHeight: 46)
            .background(on ? palette.raised : .clear, in: .rect(cornerRadius: 10))
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(on ? .isSelected : [])
    }
}

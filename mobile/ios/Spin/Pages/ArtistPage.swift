import SwiftUI

struct ArtistPage: View {
    let id: String
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout
    @State private var whole = false
    /// What the button was set to, once it was.
    @State private var subscribed: Bool?

    var body: some View {
        ScrollView {
            // Bandcamp's artists are their records, and no more.
            if isBandcamp(id: id) {
                BandcampTiles(list: .artist(id: id))
            } else {
                Loading("artist:\(id)") {
                    try await model.core.artist(id: id)
                } content: { page in
                    content(page.wrappedValue)
                }
            }
        }
        .navigationTitle(isBandcamp(id: id) ? tr("source_bandcamp") : "")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func content(_ artist: ArtistProfile) -> some View {
        LazyVStack(alignment: .leading, spacing: 10) {
            banner(artist)
            actions(artist)
            if let about = artist.description, !about.isEmpty {
                Text(about).font(.detail).foregroundStyle(palette.dim).lineLimit(whole ? nil : 3).padding(.horizontal, layout.gutter).onTapGesture { whole.toggle() }
            }
            if !artist.top.isEmpty {
                ShelfTitle(tr("artist_top"), onAll: artist.topPlaylist.map { list in { model.nav.open(.playlist(list)) } })
                ForEach(Array(artist.top.enumerated()), id: \.offset) { i, track in
                    SongRow(track: track, detail: track.album?.name) { model.playback.playAll(artist.top, at: i, source: id) }
                }
            }
            ForEach(artist.releases, id: \.title) { shelf in
                ShelfTitle(shelf.title, onAll: shelf.more.map { more in
                    { model.nav.open(.releases(artist: NamedLink(name: artist.name, id: id), title: shelf.title, from: more)) }
                })
                TileRow(tiles: shelf.tiles)
            }
            tiles("videos", artist.videos)
            tiles("playlists", artist.playlists)
            tiles("artist_similar", artist.similar)
        }
        .padding(.bottom, 24)
    }

    @ViewBuilder
    private func tiles(_ title: String, _ tiles: [Tile]) -> some View {
        if !tiles.isEmpty {
            ShelfTitle(tr(title))
            TileRow(tiles: tiles)
        }
    }

    private func banner(_ artist: ArtistProfile) -> some View {
        Color.clear
            .frame(height: layout.short ? 150 : layout.compact ? 250 : 320)
            .overlay { if let banner = artist.banner { Banner(url: banner) } }
            .overlay {
                // The name stays readable over any picture.
                LinearGradient(stops: [.init(color: .clear, location: 0.35), .init(color: palette.ground, location: 1)], startPoint: .top, endPoint: .bottom)
            }
            .clipped()
            .overlay(alignment: .bottomLeading) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(artist.name).font(.largeTitle.bold()).foregroundStyle(palette.ink).lineLimit(2).accessibilityAddTraits(.isHeader)
                    if let audience = artist.monthlyAudience {
                        Text(tr("artist_audience", short(audience)))
                    } else if let subscribers = artist.subscribers {
                        Text(tr("artist_subscribers", short(subscribers)))
                    }
                }
                .font(.detail)
                .foregroundStyle(palette.dim)
                .padding(.horizontal, layout.gutter)
            }
    }

    private func actions(_ artist: ArtistProfile) -> some View {
        let on = subscribed ?? artist.subscribed
        return Flow {
            if let first = artist.top.first {
                Pill(tr("play"), icon: "play.fill", main: true) { model.playback.playAll(artist.top, source: id) }
                Pill(tr("radio"), icon: "dot.radiowaves.left.and.right") { model.playback.playMix(first.id, mix: artist.mix) }
            }
            if let channel = artist.channelId {
                Pill(tr(on ? "subscribed" : "subscribe"), icon: on ? "checkmark" : "plus") {
                    guard model.account.signedIn else { return model.say(tr("sign_in_needed")) }
                    subscribed = !on
                    Task {
                        do {
                            try await model.core.setSubscribed(channelId: channel, on: !on)
                        } catch {
                            subscribed = on
                            model.say(error)
                        }
                    }
                }
            }
        }
        .padding(.horizontal, layout.gutter)
    }
}

private struct Banner: View {
    let url: String
    @State private var image: UIImage?

    var body: some View {
        Group {
            if let image { Image(uiImage: image).resizable().scaledToFill() } else { Color.clear }
        }
        .accessibilityHidden(true)
        .task(id: url) { image = await Pictures.shared.load(url) }
    }
}

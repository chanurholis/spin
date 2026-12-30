import SwiftUI

/// What can be done with a song: the three dots' menu, and a long press's.
struct SongMenu: View {
    let track: Track
    var row: ListRow?
    /// The playlist it's in, when that's yours.
    var playlist: String?
    @Environment(Model.self) private var model

    var body: some View {
        let youtube = !isBandcamp(id: track.id)
        Section {
            Button(tr("play_next"), systemImage: "text.line.first.and.arrowtriangle.forward") { model.playback.playNext([track]) }
            Button(tr("add_to_queue"), systemImage: "text.line.last.and.arrowtriangle.forward") { model.playback.addToQueue([track]) }
            if youtube {
                Button(tr("radio"), systemImage: "dot.radiowaves.left.and.right") { model.playback.playRadio(track) }
            }
        }
        Section {
            if youtube {
                Button(tr("add_to_playlist"), systemImage: "text.badge.plus") {
                    model.nav.sheet = model.account.signedIn ? .addTo([track.id]) : .signIn
                }
                let rating = model.account.rating(track)
                Button(tr(rating == .like ? "unlike" : "like"), systemImage: rating == .like ? "heart.slash" : "heart") {
                    model.account.rate(track, rating == .like ? .none : .like)
                }
                Button(tr(rating == .dislike ? "remove_dislike" : "dislike"), systemImage: rating == .dislike ? "hand.thumbsdown.fill" : "hand.thumbsdown") {
                    model.account.rate(track, rating == .dislike ? .none : .dislike)
                }
            }
            if let state = model.downloads[track.id]?.state, state != .failed {
                Button(tr("remove_download"), systemImage: "trash") { model.downloads.remove(track.id) }
            } else {
                Button(tr("download"), systemImage: "arrow.down.circle") { model.downloads.add([track]) }
            }
        }
        Section {
            if let album = track.album?.id {
                Button(tr("go_to_album"), systemImage: "opticaldisc") { model.nav.open(.album(album)) }
            }
            if let artist = track.artists.lazy.compactMap(\.id).first {
                Button(tr("go_to_artist"), systemImage: "person") { model.nav.open(.artist(artist)) }
            }
            if youtube {
                Button(tr("related"), systemImage: "sparkles") { model.nav.open(.related(track.id)) }
            }
            ShareLink(item: shareLink(track.id)) { Label(tr("share"), systemImage: "square.and.arrow.up") }
        }
        if let row, let playlist {
            Button(tr("remove_from_playlist"), systemImage: "minus.circle", role: .destructive) {
                model.attempt {
                    try await model.core.removeFromPlaylist(playlist: playlist, rows: [row])
                    model.account.changed()
                    model.say(tr("playlist_removed"))
                }
            }
        }
    }
}

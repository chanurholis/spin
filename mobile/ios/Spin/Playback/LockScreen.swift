import MediaPlayer
import UIKit

/// The player on the lock screen, in Control Center and on the headphones' buttons.
@MainActor
final class LockScreen {
    private unowned let model: Model
    private var artwork: (url: String, picture: MPMediaItemArtwork)?
    private var fetching: String?

    init(_ model: Model) {
        self.model = model
        let commands = MPRemoteCommandCenter.shared()
        func on(_ command: MPRemoteCommand, _ what: @escaping @MainActor (Playback) -> Void) {
            // Called on the main thread.
            command.addTarget { [weak model] _ in
                MainActor.assumeIsolated {
                    guard let playback = model?.playback, playback.current != nil else { return .noActionableNowPlayingItem }
                    what(playback)
                    return .success
                }
            }
        }
        on(commands.playCommand) { if !$0.playing { $0.toggle() } }
        on(commands.pauseCommand) { if $0.playing { $0.toggle() } }
        on(commands.togglePlayPauseCommand) { $0.toggle() }
        on(commands.nextTrackCommand) { $0.next() }
        on(commands.previousTrackCommand) { $0.previous() }
        commands.changePlaybackPositionCommand.addTarget { [weak model] event in
            guard let to = (event as? MPChangePlaybackPositionCommandEvent)?.positionTime else { return .commandFailed }
            MainActor.assumeIsolated { model?.playback.seek(to: to) }
            return .success
        }
    }

    func update() {
        let center = MPNowPlayingInfoCenter.default()
        guard let playback = model.playback, let track = playback.current else {
            center.nowPlayingInfo = nil
            return
        }
        var info: [String: Any] = [
            MPMediaItemPropertyTitle: track.title,
            MPMediaItemPropertyArtist: track.artistLine,
            MPMediaItemPropertyPlaybackDuration: playback.duration,
            MPNowPlayingInfoPropertyElapsedPlaybackTime: playback.position,
            MPNowPlayingInfoPropertyPlaybackRate: playback.playing && !playback.loading ? Double(playback.rate) : 0,
            MPNowPlayingInfoPropertyMediaType: MPNowPlayingInfoMediaType.audio.rawValue,
        ]
        info[MPMediaItemPropertyAlbumTitle] = track.album?.name
        if let url = track.artwork.large ?? track.artwork.medium {
            if artwork?.url == url { info[MPMediaItemPropertyArtwork] = artwork?.picture } else { fetch(url) }
        }
        center.nowPlayingInfo = info
        center.playbackState = playback.playing ? .playing : .paused
    }

    private func fetch(_ url: String) {
        guard fetching != url else { return }
        fetching = url
        Task {
            guard let image = await Pictures.shared.load(url), fetching == url else { return }
            artwork = (url, Self.picture(image))
            update()
        }
    }

    /// The system asks for the picture on a thread of its own, so this can't be the main one's.
    private nonisolated static func picture(_ image: UIImage) -> MPMediaItemArtwork {
        MPMediaItemArtwork(boundsSize: image.size) { _ in image }
    }
}

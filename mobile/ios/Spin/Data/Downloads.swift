import Network
import SwiftUI

/// The songs on this phone, and the ones on their way. The core does the downloading.
@MainActor
@Observable
final class Downloads {
    @ObservationIgnored private unowned let model: Model
    private(set) var all: [Download] = []
    @ObservationIgnored private let network = NWPathMonitor()
    @ObservationIgnored private var metered = false
    @ObservationIgnored private var background = UIBackgroundTaskIdentifier.invalid

    init(_ model: Model) {
        self.model = model
        all = model.core.downloads()
        network.pathUpdateHandler = { [weak self] path in
            let metered = path.isExpensive
            Task { @MainActor in self?.metered = metered }
        }
        network.start(queue: .global(qos: .utility))
        model.core.setDownloadListener(listener: Watcher(
            changed: { [weak self] download in self?.took(download) },
            idle: { [weak self] in self?.rest() }
        ))
    }

    subscript(id: String) -> Download? { all.first { $0.track.id == id } }

    func has(_ id: String) -> Bool { self[id]?.state == .done }

    var done: [Track] { all.filter { $0.state == .done }.map(\.track) }

    func add(_ tracks: [Track]) {
        let new = tracks.filter { self[$0.id] == nil || self[$0.id]?.state == .failed }
        guard !new.isEmpty else { return }
        if model.settings.wifiDownloads && metered { return model.say(tr("download_wifi_needed")) }
        model.core.download(tracks: new)
        all = model.core.downloads()
        model.say(tr("download_starting"))
        // iOS gives an app that left the screen some more time for this; what's left then
        // goes on when it's back, or while music plays.
        if background == .invalid {
            background = UIApplication.shared.beginBackgroundTask { [weak self] in
                MainActor.assumeIsolated { self?.rest() }
            }
        }
    }

    func remove(_ id: String) {
        model.core.removeDownload(id: id)
        all.removeAll { $0.track.id == id }
    }

    private func took(_ download: Download) {
        if let at = all.firstIndex(where: { $0.track.id == download.track.id }) { all[at] = download } else { all.append(download) }
    }

    private func rest() {
        guard background != .invalid else { return }
        UIApplication.shared.endBackgroundTask(background)
        background = .invalid
    }
}

/// Brings what the core's threads say to the main one.
private final class Watcher: DownloadListener, @unchecked Sendable {
    private let onChange: @MainActor (Download) -> Void
    private let onIdle: @MainActor () -> Void

    init(changed: @escaping @MainActor (Download) -> Void, idle: @escaping @MainActor () -> Void) {
        onChange = changed
        onIdle = idle
    }

    func changed(download: Download) {
        DispatchQueue.main.async { MainActor.assumeIsolated { self.onChange(download) } }
    }

    func idle() {
        DispatchQueue.main.async { MainActor.assumeIsolated { self.onIdle() } }
    }
}

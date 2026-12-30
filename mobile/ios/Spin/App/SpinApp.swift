import AVFoundation
import SwiftUI

@main
struct SpinApp: App {
    @State private var model = Model()
    @Environment(\.scenePhase) private var phase

    init() {
        // Covers, for as long as the phone has room for them.
        URLCache.shared = URLCache(memoryCapacity: 32 << 20, diskCapacity: 256 << 20)
    }

    var body: some Scene {
        WindowGroup {
            Root()
                .environment(model)
                .environment(model.nav)
                .preferredColorScheme(model.settings.look.scheme)
                .onOpenURL { model.open(link: $0.absoluteString) }
        }
        .onChange(of: phase) { _, now in
            if now != .active { model.playback.save() }
        }
    }
}

/// What lives as long as the app does. Everything here is used on the main thread; the
/// core has its own.
@MainActor
@Observable
final class Model {
    @ObservationIgnored let core: SpinCore
    let settings: AppSettings
    let nav = Nav()
    /// Something to tell the listener, for a moment.
    private(set) var notice: String?

    @ObservationIgnored private(set) var account: Account!
    @ObservationIgnored private(set) var downloads: Downloads!
    @ObservationIgnored private(set) var playback: Playback!
    @ObservationIgnored private(set) var turntable: Turntable!
    @ObservationIgnored private(set) var together: Together!
    /// Pages already loaded, so that going back shows them at once.
    @ObservationIgnored private(set) var pages: [String: Any] = [:]
    @ObservationIgnored private var pageOrder: [String] = []
    @ObservationIgnored private var noticeTask: Task<Void, Never>?

    init() {
        settings = AppSettings()
        let support = URL.applicationSupportDirectory
        core = SpinCore(
            config: CoreConfig(
                dataDir: support.appending(path: "core").path(percentEncoded: false),
                downloadsDir: support.appending(path: "downloads").path(percentEncoded: false),
                language: settings.contentLanguage,
                country: settings.contentCountry,
                // AVPlayer has no Opus in WebM.
                aacOnly: true
            ),
            platform: Secrets()
        )
        settings.apply(to: core)
        account = Account(self)
        downloads = Downloads(self)
        playback = Playback(self)
        turntable = Turntable(self)
        together = Together(self)
        playback.restore()
        account.refresh()
    }

    func page(_ key: String) -> Any? { pages[key] }

    func keep(_ value: Any, as key: String) {
        pageOrder.removeAll { $0 == key }
        pageOrder.append(key)
        pages[key] = value
        while pageOrder.count > 40 { pages[pageOrder.removeFirst()] = nil }
    }

    func forget(_ key: String? = nil) {
        if let key { pages[key] = nil } else { pages = [:] }
    }

    func say(_ text: String) {
        guard !text.isEmpty else { return }
        notice = text
        AccessibilityNotification.Announcement(text).post()
        noticeTask?.cancel()
        noticeTask = Task {
            try? await Task.sleep(for: .seconds(2.6))
            if !Task.isCancelled { notice = nil }
        }
    }

    func say(_ problem: Error) {
        // Whoever asked has gone.
        if problem is CancellationError { return }
        say(words(problem))
    }

    func words(_ problem: Error) -> String {
        switch problem as? CoreError {
        case .Offline: tr("offline_title")
        case .SignInNeeded: tr("sign_in_needed")
        case .Failed(let reason): reason
        case nil: problem.localizedDescription
        }
    }

    /// Runs something that can fail, and says so when it does.
    func attempt(_ what: @escaping @MainActor () async throws -> Void) {
        Task {
            do { try await what() } catch { say(error) }
        }
    }

    /// A link opened with Spin.
    func open(link: String) {
        attempt { [self] in
            switch try await core.openLink(text: link) {
            case .song(let track): playback.playRadio(track)
            case .album(let id): nav.open(.album(id))
            case .playlist(let id): nav.open(.playlist(id))
            case .artist(let id): nav.open(.artist(id))
            case .room(let code):
                nav.open(.together)
                together.join(code)
            case nil: say(tr("search_none", link))
            }
        }
    }
}

/// A text of the app: mobile/strings has them.
func tr(_ key: String, _ values: String...) -> String {
    let text = NSLocalizedString(key, comment: "")
    return values.isEmpty ? text : String(format: text, arguments: values)
}

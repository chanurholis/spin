import AVFoundation
import SwiftUI
import WebKit

/// Picks a playlist of the listener's for some songs.
struct AddToSheet: View {
    let songs: [String]
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @State private var naming = false

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    row { Image(systemName: "plus").frame(width: 44, height: 44).background(palette.raised, in: .rect(cornerRadius: 6)) } text: { Text(tr("playlist_new")) } action: { naming = true }
                    Loading("library:\(LibraryKind.playlists)") {
                        try await model.core.library(kind: .playlists)
                    } content: { tiles in
                        ForEach(Array(tiles.wrappedValue.enumerated()), id: \.offset) { _, tile in
                            // Liking a song is what puts it in Liked music.
                            if case .playlist(let id) = tile.target, id.replacingOccurrences(of: "VL", with: "", options: .anchored) != likedMusic() {
                                row { Cover(tile.artwork, radius: 6).frame(width: 44) } text: { Text(tile.title) } action: { add(to: id, named: tile.title) }
                            }
                        }
                    }
                }
            }
            .background(palette.surface)
            .navigationTitle(tr("add_to_playlist"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button(tr("cancel")) { model.nav.sheet = nil } } }
        }
        .presentationDetents([.medium, .large])
        .newPlaylist($naming) { name in
            model.nav.sheet = nil
            model.attempt {
                _ = try await model.core.createPlaylist(title: name, songs: songs)
                model.account.changed()
                model.say(tr("playlist_added", name))
            }
        }
    }

    private func add(to id: String, named name: String) {
        model.nav.sheet = nil
        model.attempt {
            let added = try await model.core.addToPlaylist(playlist: id, songs: songs)
            model.forget("list:\(id)")
            model.say(tr(added ? "playlist_added" : "playlist_has_it", name))
        }
    }

    private func row(@ViewBuilder icon: () -> some View, @ViewBuilder text: () -> some View, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: 14) {
                icon()
                text().font(.subheadline).lineLimit(1)
                Spacer(minLength: 0)
            }
            .foregroundStyle(palette.ink)
            .padding(.horizontal, 20)
            .frame(minHeight: 60)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
    }
}

extension View {
    /// Asks for one line of text.
    func askText(_ title: String, label: String, action: String, shown: Binding<Bool>, done: @escaping (String) -> Void) -> some View {
        modifier(AskText(title: title, label: label, action: action, shown: shown, done: done))
    }

    func newPlaylist(_ shown: Binding<Bool>, create: @escaping (String) -> Void) -> some View {
        askText(tr("playlist_new"), label: tr("playlist_name"), action: tr("playlist_create"), shown: shown, done: create)
    }
}

private struct AskText: ViewModifier {
    let title: String
    let label: String
    let action: String
    @Binding var shown: Bool
    let done: (String) -> Void
    @State private var text = ""

    func body(content: Content) -> some View {
        content.alert(title, isPresented: $shown) {
            TextField(label, text: $text)
            Button(action) {
                let typed = text.trimmingCharacters(in: .whitespacesAndNewlines)
                text = ""
                if !typed.isEmpty { done(typed) }
            }
            Button(tr("cancel"), role: .cancel) { text = "" }
        }
    }
}

/// Listens to what plays around the phone and names it.
struct RecognizeSheet: View {
    private enum Now { case listening, identifying, nothing, notAllowed }

    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.openURL) private var openURL
    @State private var now = Now.listening
    @State private var round = 0
    /// A song known by name that isn't on YouTube Music as such, and what's closest there.
    @State private var named: String?
    @State private var nearest: Track?

    var body: some View {
        VStack(spacing: 14) {
            ZStack {
                Circle().fill(palette.red.opacity(0.25))
                    .frame(width: 120)
                    .phaseAnimator([0.85, 1.12]) { ring, scale in ring.scaleEffect(scale) } animation: { _ in .easeInOut(duration: 0.9) }
                    .opacity(now == .listening ? 1 : 0)
                Image(systemName: "mic.fill").font(.system(size: 34)).foregroundStyle(palette.onRed).frame(width: 88, height: 88).background(palette.red, in: .circle)
            }
            .frame(height: 140)
            Text(named ?? tr(title)).font(.shelf).foregroundStyle(palette.ink)
            if named != nil {
                if let nearest {
                    Text(tr("recognize_nearest")).font(.detail).foregroundStyle(palette.dim)
                    SongRow(track: nearest) {
                        model.nav.sheet = nil
                        model.playback.playRadio(nearest)
                    }
                }
                Pill(tr("retry")) { round += 1 }
            } else {
                if let hint { Text(tr(hint)).font(.subheadline).foregroundStyle(palette.dim) }
                if now == .nothing { Pill(tr("retry")) { round += 1 } }
                if now == .notAllowed { Pill(tr("nav_settings")) { openURL(URL(string: UIApplication.openSettingsURLString)!) } }
            }
        }
        .multilineTextAlignment(.center)
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(palette.surface)
        .task(id: round) { await listen() }
    }

    private var title: String {
        switch now {
        case .listening: "recognize_listening"
        case .identifying: "recognize_identifying"
        case .nothing: "recognize_none"
        case .notAllowed: "recognize"
        }
    }

    private var hint: String? {
        switch now {
        case .listening: "recognize_listening_hint"
        case .identifying: nil
        case .nothing: "recognize_none_hint"
        case .notAllowed: "recognize_permission"
        }
    }

    private func listen() async {
        named = nil
        nearest = nil
        now = .listening
        guard await AVAudioApplication.requestRecordPermission() else { return now = .notAllowed }
        // It would hear the phone's own music.
        if model.playback.playing { model.playback.toggle() }
        do {
            let heard = try await Microphone.record(seconds: 10, rate: Double(recognizeSampleRate()))
            now = .identifying
            switch try await model.core.recognize(samples: heard) {
            case .nothing: now = .nothing
            case .song(let track):
                model.nav.sheet = nil
                model.playback.playRadio(track)
            case .named(let title, let artist, let nearest):
                named = "\(title), \(artist)"
                self.nearest = nearest
            }
        } catch {
            if Task.isCancelled { return }
            now = .nothing
            model.say(error)
        }
    }
}

/// The microphone, for as long as it takes to know a song.
private enum Microphone {
    static func record(seconds: Double, rate: Double) async throws -> [Float] {
        let session = AVAudioSession.sharedInstance()
        try session.setCategory(.playAndRecord, mode: .measurement, options: [.defaultToSpeaker, .allowBluetoothA2DP])
        try session.setActive(true)
        // Back to a music app's session, with its AirPlay and its place on the lock screen.
        defer { try? session.setCategory(.playback, mode: .default, policy: .longFormAudio) }

        let engine = AVAudioEngine()
        let input = engine.inputNode
        let from = input.outputFormat(forBus: 0)
        guard from.sampleRate > 0,
              let to = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: rate, channels: 1, interleaved: false),
              let converter = AVAudioConverter(from: from, to: to) else { throw CoreError.Failed(reason: tr("recognize_permission")) }
        let (pieces, continuation) = AsyncStream.makeStream(of: [Float].self)
        input.installTap(onBus: 0, bufferSize: 4096, format: from) { buffer, _ in
            let room = AVAudioFrameCount(Double(buffer.frameLength) * rate / from.sampleRate) + 64
            guard let out = AVAudioPCMBuffer(pcmFormat: to, frameCapacity: room) else { return }
            var given = false
            converter.convert(to: out, error: nil) { _, status in
                status.pointee = given ? .noDataNow : .haveData
                defer { given = true }
                return given ? nil : buffer
            }
            if let samples = out.floatChannelData?[0] { continuation.yield(Array(UnsafeBufferPointer(start: samples, count: Int(out.frameLength)))) }
        }
        defer {
            input.removeTap(onBus: 0)
            engine.stop()
            continuation.finish()
        }
        try engine.start()
        let want = Int(seconds * rate)
        var heard: [Float] = []
        for await piece in pieces {
            heard += piece
            if heard.count >= want { break }
        }
        try Task.checkCancellation()
        return Array(heard.prefix(want))
    }
}

/// Google's own sign-in page. Spin never sees the password: once YouTube Music itself opens,
/// its cookies are the session, and they stay in the phone's keychain.
struct SignInSheet: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @State private var checking = false
    @State private var round = 0

    var body: some View {
        NavigationStack {
            ZStack {
                SignInWeb { cookie in check(cookie) }.id(round)
                if checking {
                    VStack(spacing: 0) {
                        Spinner()
                        Text(tr("sign_in_checking")).font(.subheadline).foregroundStyle(palette.dim)
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(palette.ground)
                }
            }
            .navigationTitle(tr("sign_in_title"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button(tr("cancel")) { model.nav.sheet = nil } } }
        }
        .interactiveDismissDisabled()
    }

    private func check(_ cookie: String) {
        guard !checking else { return }
        checking = true
        Task {
            do {
                try await model.account.signIn(cookie: cookie)
                model.nav.sheet = nil
            } catch {
                model.say(error)
                checking = false
                round += 1
            }
        }
    }
}

private struct SignInWeb: UIViewRepresentable {
    let onSession: (String) -> Void

    func makeCoordinator() -> Coordinator { Coordinator(onSession) }

    func makeUIView(context: Context) -> WKWebView {
        let view = WKWebView()
        // Google turns away a browser that says it's inside an app: this is what Safari says.
        let version = UIDevice.current.systemVersion.split(separator: ".").prefix(2).joined(separator: ".")
        view.customUserAgent = "Mozilla/5.0 (iPhone; CPU iPhone OS \(version.replacingOccurrences(of: ".", with: "_")) like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/\(version) Mobile/15E148 Safari/604.1"
        view.navigationDelegate = context.coordinator
        view.load(URLRequest(url: URL(string: signInUrl())!))
        return view
    }

    func updateUIView(_ view: WKWebView, context: Context) {}

    final class Coordinator: NSObject, WKNavigationDelegate {
        private let onSession: (String) -> Void

        init(_ onSession: @escaping (String) -> Void) { self.onSession = onSession }

        func webView(_ view: WKWebView, didFinish navigation: WKNavigation!) {
            guard let url = view.url, isSignedInPage(url: url.absoluteString) else { return }
            view.configuration.websiteDataStore.httpCookieStore.getAllCookies { [onSession] all in
                // The ones a browser would send to music.youtube.com.
                let cookie = all.filter { "music.youtube.com".hasSuffix($0.domain.trimmingPrefix(".")) }
                    .map { "\($0.name)=\($0.value)" }
                    .joined(separator: "; ")
                if hasSession(cookie: cookie) { onSession(cookie) }
            }
        }
    }
}

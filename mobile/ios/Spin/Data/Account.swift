import SwiftUI
import WebKit

/// Who's signed in, and what they like.
@MainActor
@Observable
final class Account {
    @ObservationIgnored private unowned let model: Model
    private(set) var signedIn: Bool
    private(set) var info: AccountInfo?
    /// Changes with the sign-in, and with what a page of the library would show.
    private(set) var version = 0
    private var ratings: [String: Rating] = [:]

    init(_ model: Model) {
        self.model = model
        signedIn = model.core.isSignedIn()
    }

    func refresh() {
        guard signedIn else { return }
        Task {
            // Offline, or signed out elsewhere: the first page to need it says so.
            try? await model.core.refreshSession()
            info = try? await model.core.accountInfo()
        }
    }

    func signIn(cookie: String) async throws {
        try await model.core.signIn(cookie: cookie)
        signedIn = true
        ratings = [:]
        changed()
        info = try? await model.core.accountInfo()
    }

    func signOut() {
        model.core.signOut()
        signedIn = false
        info = nil
        ratings = [:]
        changed()
        model.say(tr("signed_out"))
        Task {
            // Or the next sign-in would find the account still there.
            let store = WKWebsiteDataStore.default()
            await store.removeData(ofTypes: WKWebsiteDataStore.allWebsiteDataTypes(), modifiedSince: .distantPast)
        }
    }

    func changed() {
        model.forget()
        version += 1
    }

    func rating(_ track: Track) -> Rating? { ratings[track.id] }

    /// Asks for a song's rating, once.
    func wantRating(_ track: Track) async {
        guard signedIn, !isBandcamp(id: track.id), ratings[track.id] == nil else { return }
        if let rating = try? await model.core.rating(track: track) { ratings[track.id] = rating }
    }

    func rate(_ track: Track, _ rating: Rating) {
        guard signedIn else { return model.say(tr("sign_in_needed")) }
        let before = ratings[track.id] ?? Rating.none
        ratings[track.id] = rating
        Task {
            do {
                try await model.core.rate(track: track, rating: rating)
            } catch {
                ratings[track.id] = before
                model.say(error)
            }
        }
    }
}

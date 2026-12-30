import SwiftUI

enum Look: String, CaseIterable {
    case system, dark, light

    var scheme: ColorScheme? {
        switch self {
        case .system: nil
        case .dark: .dark
        case .light: .light
        }
    }

    var title: String {
        switch self {
        case .system: tr("settings_theme_system")
        case .dark: tr("settings_theme_dark")
        case .light: tr("settings_theme_light")
        }
    }
}

/// The app's settings: read by the screens as they change, and kept as they're set.
@MainActor
@Observable
final class AppSettings {
    @ObservationIgnored private let saved = UserDefaults.standard

    var highQuality: Bool { didSet { saved.set(highQuality, forKey: "high_quality") } }
    var loudness: Bool { didSet { saved.set(loudness, forKey: "loudness") } }
    var autoplay: Bool { didSet { saved.set(autoplay, forKey: "autoplay") } }
    var wifiDownloads: Bool { didSet { saved.set(wifiDownloads, forKey: "wifi_downloads") } }
    var restricted: Bool { didSet { saved.set(restricted, forKey: "restricted") } }
    var videos: Bool { didSet { saved.set(videos, forKey: "videos") } }
    /// Which side of the app shows: YouTube Music's or Bandcamp's.
    var bandcamp: Bool { didSet { saved.set(bandcamp, forKey: "bandcamp") } }
    var roomName: String { didSet { saved.set(roomName, forKey: "room_name") } }
    var contentLanguage: String { didSet { saved.set(contentLanguage, forKey: "content_language") } }
    var contentCountry: String { didSet { saved.set(contentCountry, forKey: "content_country") } }
    var look: Look { didSet { saved.set(look.rawValue, forKey: "look") } }

    init() {
        let saved = UserDefaults.standard
        func flag(_ key: String, _ otherwise: Bool) -> Bool { saved.object(forKey: key) as? Bool ?? otherwise }
        highQuality = flag("high_quality", true)
        loudness = flag("loudness", true)
        autoplay = flag("autoplay", true)
        wifiDownloads = flag("wifi_downloads", true)
        restricted = flag("restricted", false)
        videos = flag("videos", true)
        bandcamp = flag("bandcamp", false)
        roomName = saved.string(forKey: "room_name") ?? ""
        contentLanguage = saved.string(forKey: "content_language") ?? Locale.preferredLanguages.first ?? "en"
        contentCountry = saved.string(forKey: "content_country") ?? Locale.current.region?.identifier ?? "US"
        look = saved.string(forKey: "look").flatMap(Look.init(rawValue:)) ?? .system
    }

    func apply(to core: SpinCore) {
        core.setHighQuality(on: highQuality)
        core.setRestricted(on: restricted)
        core.setContentLocale(language: contentLanguage, country: contentCountry)
    }
}

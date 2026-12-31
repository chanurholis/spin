import SwiftUI

/// The colors, by the names the Android app and the mockup (docs/mobile/mockup) use too.
struct Palette: Equatable {
    var ground: Color
    var surface: Color
    var raised: Color
    var ink: Color
    var dim: Color
    var line: Color
    var redText: Color
    let red = Color(hex: 0xD7263D)
    let onRed = Color.white
    let bandcamp = Color(hex: 0x1DA0C3)

    static let dark = Palette(
        ground: Color(hex: 0x0B0B0D), surface: Color(hex: 0x17171B), raised: Color(hex: 0x232329),
        ink: Color(hex: 0xF2F0EE), dim: Color(hex: 0xA5A2AB), line: .white.opacity(0.09), redText: Color(hex: 0xFF6474)
    )
    static let light = Palette(
        ground: Color(hex: 0xF3F3F5), surface: .white, raised: Color(hex: 0xE6E6EA),
        ink: Color(hex: 0x17171B), dim: Color(hex: 0x5E5B66), line: .black.opacity(0.10), redText: Color(hex: 0xB91C31)
    )
    /// Now playing's, over the cover's color.
    static let player = Palette(
        ground: .black, surface: .white.opacity(0.10), raised: .white.opacity(0.13),
        ink: .white, dim: .white.opacity(0.68), line: .white.opacity(0.20), redText: Color(hex: 0xFF8793)
    )
}

extension Color {
    init(hex: UInt32) {
        self.init(.sRGB, red: Double(hex >> 16 & 255) / 255, green: Double(hex >> 8 & 255) / 255, blue: Double(hex & 255) / 255)
    }
}

/// The app's text sizes, which grow with the phone's.
extension Font {
    static let hero = Font.title2.bold()
    static let shelf = Font.title3.bold()
    static let name = Font.subheadline.weight(.semibold)
    static let detail = Font.footnote
}

private struct PaletteKey: EnvironmentKey { static let defaultValue = Palette.dark }
private struct FrameKey: EnvironmentKey { static let defaultValue = AppFrame(width: 393, height: 852) }

extension EnvironmentValues {
    var palette: Palette {
        get { self[PaletteKey.self] }
        set { self[PaletteKey.self] = newValue }
    }

    var frame: AppFrame {
        get { self[FrameKey.self] }
        set { self[FrameKey.self] = newValue }
    }
}

/// How the app is laid out for the room it has: docs/mobile/PRD.md has the rules.
struct AppFrame: Equatable {
    var width: CGFloat
    var height: CGFloat

    /// A phone on its side: nothing stands above anything it needn't.
    var short: Bool { height <= 480 }
    var compact: Bool { width < 600 }
    var sidebar: Bool { width >= 840 && !short }
    /// Lyrics or the queue beside the cover.
    var twoColumns: Bool { !compact && width >= height }
    /// The rack beside the deck.
    var deckAside: Bool { sidebar || short }
    var gutter: CGFloat { sidebar ? 28 : compact ? 16 : 24 }
    var card: CGFloat { compact ? 148 : 168 }
    /// A record in the turntable's rack.
    var sleeve: CGFloat { sidebar ? 116 : 92 }
}

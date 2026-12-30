import SwiftUI
import UIKit

/// The covers: kept in memory while there's room, on the phone by `URLCache`.
@MainActor
final class Pictures {
    static let shared = Pictures()
    private let kept = NSCache<NSString, UIImage>()
    private var coming: [String: Task<UIImage?, Never>] = [:]

    init() { kept.totalCostLimit = 64 << 20 }

    func have(_ url: String) -> UIImage? { kept.object(forKey: url as NSString) }

    func load(_ url: String) async -> UIImage? {
        if let image = have(url) { return image }
        if let task = coming[url] { return await task.value }
        let task = Task { await Self.fetch(url) }
        coming[url] = task
        let image = await task.value
        coming[url] = nil
        if let image { kept.setObject(image, forKey: url as NSString, cost: Int(image.size.width * image.size.height * image.scale * image.scale) * 4) }
        return image
    }

    private nonisolated static func fetch(_ url: String) async -> UIImage? {
        guard let url = URL(string: url) else { return nil }
        let request = URLRequest(url: url, cachePolicy: .returnCacheDataElseLoad)
        guard let (data, _) = try? await URLSession.shared.data(for: request) else { return nil }
        // Decoded here, or the first drawing would do it on the main thread.
        return await UIImage(data: data)?.byPreparingForDisplay()
    }
}

/// A cover: a rounded square, or a circle for a person.
struct Cover: View {
    let url: String?
    var boxed = false
    var radius: CGFloat = 8
    var round = false
    var blank = "music.note"
    @Environment(\.palette) private var palette
    @State private var image: UIImage?

    init(_ url: String?, boxed: Bool = false, radius: CGFloat = 8, round: Bool = false) {
        self.url = url
        self.boxed = boxed
        self.radius = radius
        self.round = round
        _image = State(initialValue: url.flatMap { Pictures.shared.have($0) })
    }

    init(_ art: Artwork, radius: CGFloat = 8, round: Bool = false) {
        self.init(art.medium ?? art.small, boxed: art.boxed, radius: radius, round: round)
    }

    var body: some View {
        Color.clear
            .aspectRatio(1, contentMode: .fit)
            .overlay {
                if let image {
                    // A video's still has black bars above and below: grown past the
                    // square, they're cut off.
                    Image(uiImage: image).resizable().scaledToFill().scaleEffect(boxed ? 4 / 3 : 1)
                } else if url == nil {
                    Image(systemName: blank).foregroundStyle(palette.dim)
                }
            }
            .background(palette.raised)
            .clipShape(RoundedRectangle(cornerRadius: round ? 1000 : radius))
            .accessibilityHidden(true)
            .task(id: url) {
                guard let url else { return image = nil }
                if let have = Pictures.shared.have(url) { return image = have }
                image = nil
                image = await Pictures.shared.load(url)
            }
    }
}

/// A dark color from a cover, for the player behind it: white text stays readable on it.
@MainActor
func coverTone(_ url: String?) async -> Color {
    let none = Color(hex: 0x26262C)
    guard let url, let image = await Pictures.shared.load(url)?.cgImage else { return none }
    let side = 24
    var pixels = [UInt8](repeating: 0, count: side * side * 4)
    let drawn = pixels.withUnsafeMutableBytes { bytes -> Bool in
        guard let context = CGContext(
            data: bytes.baseAddress, width: side, height: side, bitsPerComponent: 8, bytesPerRow: side * 4,
            space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else { return false }
        context.draw(image, in: CGRect(x: 0, y: 0, width: side, height: side))
        return true
    }
    guard drawn else { return none }
    // The mean color, the vivid pixels counting most, brought to one darkness.
    var sum = SIMD3<Double>.zero
    var weights = 0.0
    for at in stride(from: 0, to: pixels.count, by: 4) {
        let color = SIMD3(Double(pixels[at]), Double(pixels[at + 1]), Double(pixels[at + 2])) / 255
        let weight = 0.05 + color.max() - color.min()
        sum += color * weight
        weights += weight
    }
    let mean = sum / weights
    let light = 0.2126 * mean.x + 0.7152 * mean.y + 0.0722 * mean.z
    let tone = mean * (light > 0.16 ? 0.16 / light : 1)
    return Color(red: tone.x, green: tone.y, blue: tone.z)
}

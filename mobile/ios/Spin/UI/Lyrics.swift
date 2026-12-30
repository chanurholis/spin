import SwiftUI

struct LyricsView: View {
    let track: Track
    @Environment(Model.self) private var model

    var body: some View {
        // A song without lyrics is an answer too, so the optional is what's kept.
        Loading("lyrics:\(track.id)") {
            Found(lyrics: try await model.core.lyrics(track: track))
        } content: { found in
            if let lyrics = found.wrappedValue.lyrics, !lyrics.lines.isEmpty {
                LyricLines(lyrics: lyrics)
            } else {
                NoticeView(text: tr("lyrics_none"), icon: "quote.bubble")
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .id(track.id)
    }

    private struct Found { let lyrics: SongLyrics? }
}

private struct LyricLines: View {
    let lyrics: SongLyrics
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @State private var now = -1
    @State private var letGo = Date.distantPast

    var body: some View {
        let timed = lyrics.timing != .plain
        GeometryReader { room in
            ScrollViewReader { scroll in
                ScrollView(showsIndicators: false) {
                    LazyVStack(spacing: 0) {
                        ForEach(Array(lyrics.lines.enumerated()), id: \.offset) { i, line in
                            LyricLineView(line: line, place: timed ? (i - now).signum() : 0, byWord: lyrics.timing == .word)
                                .id(i)
                                .contentShape(.rect)
                                .onTapGesture { if timed { model.playback.seek(to: Double(line.startMs) / 1000) } }
                        }
                        VStack(alignment: .leading, spacing: 4) {
                            if !lyrics.songwriters.isEmpty { Text(lyrics.songwriters.joined(separator: ", ")) }
                            Text(tr("lyrics_source", lyrics.source))
                        }
                        .font(.detail)
                        .foregroundStyle(palette.dim)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 24)
                    }
                    .padding(.top, timed ? room.size.height * 0.3 : 12)
                    .padding(.bottom, room.size.height * 0.5)
                }
                .simultaneousGesture(DragGesture().onChanged { _ in letGo = .now })
                .onChange(of: now) { _, now in
                    // Someone reading ahead is left alone for a while.
                    guard now >= 0, Date.now.timeIntervalSince(letGo) > 3 else { return }
                    withAnimation(.easeInOut(duration: 0.45)) { scroll.scrollTo(now, anchor: UnitPoint(x: 0, y: 0.3)) }
                }
            }
        }
        .task {
            while timed, !Task.isCancelled {
                let at = Int32(clamping: Int(model.playback.position * 1000))
                let line = lyrics.lines.lastIndex { $0.startMs <= at } ?? 0
                if line != now { now = line }
                try? await Task.sleep(for: .milliseconds(80))
            }
        }
    }
}

/// `place` is below 0 for a line that was sung, 0 for the one that is, above for what's to
/// come.
private struct LyricLineView: View {
    let line: LyricLine
    let place: Int
    let byWord: Bool
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        let size: CGFloat = layout.short ? 22 : layout.compact ? 27 : 32
        VStack(alignment: line.otherVoice ? .trailing : .leading, spacing: 4) {
            Group {
                if line.instrumental {
                    Image(systemName: "music.note")
                } else if place == 0, byWord, !line.words.isEmpty {
                    TimelineView(.animation(paused: !model.playback.playing)) { _ in
                        let at = model.playback.position * 1000
                        Flow(spacing: 0, line: size * 0.2, alignment: line.otherVoice ? .trailing : .leading) {
                            ForEach(Array(line.words.enumerated()), id: \.offset) { SungWord(word: $1, at: at) }
                        }
                    }
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel(line.text)
                } else {
                    Text(line.text)
                }
            }
            .font(.system(size: size, weight: .bold))
            if !line.background.isEmpty { Text(line.background.map(\.text).joined()).font(.system(size: size * 0.7, weight: .bold)) }
            if let romanization = line.romanization, !romanization.isEmpty { Text(romanization).font(.subheadline).foregroundStyle(palette.dim) }
        }
        .foregroundStyle(palette.ink)
        .multilineTextAlignment(line.otherVoice ? .trailing : .leading)
        .frame(maxWidth: .infinity, alignment: line.otherVoice ? .trailing : .leading)
        .opacity(place == 0 ? 1 : place < 0 ? 0.3 : 0.45)
        .animation(.easeInOut(duration: 0.3), value: place)
        .padding(.vertical, 9)
    }
}

/// A word that fills with white as it's sung.
private struct SungWord: View {
    let word: LyricWord
    let at: Double

    var body: some View {
        let from = Double(word.startMs), to = Double(word.endMs)
        let sung = to > from ? min(max((at - from) / (to - from), 0), 1) : at >= from ? 1 : 0
        let rest = Color.white.opacity(0.4)
        // A space at a text's end takes no room, unless it's one that doesn't break.
        Text(word.text.replacingOccurrences(of: " ", with: "\u{a0}")).foregroundStyle(LinearGradient(
            stops: [.init(color: sung == 0 ? rest : .white, location: max(0, sung - 0.08)), .init(color: sung == 1 ? .white : rest, location: min(1, sung + 0.08))],
            startPoint: .leading, endPoint: .trailing
        ))
    }
}

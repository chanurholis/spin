import AVFoundation
import XCTest

/// Goes through the app as a listener would and keeps a picture of each page: `sh tour.sh`.
/// It plays from Bandcamp, since YouTube asks a rented Mac's address to sign in.
final class Tour: XCTestCase {
    /// Whether this Mac plays anything at all: a rented one may have nothing to play sound
    /// on, and then a song that doesn't move says nothing about the app.
    @MainActor
    private func canPlay() async throws -> Bool {
        let rate = 44100.0
        let tone = FileManager.default.temporaryDirectory.appending(path: "tone.wav")
        try autoreleasepool {
            let format = AVAudioFormat(standardFormatWithSampleRate: rate, channels: 1)!
            let sound = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(rate * 10))!
            sound.frameLength = sound.frameCapacity
            for i in 0..<Int(sound.frameLength) { sound.floatChannelData![0][i] = Float(0.1 * sin(2 * Double.pi * 440 * Double(i) / rate)) }
            try AVAudioFile(forWriting: tone, settings: format.settings).write(from: sound)
        }
        let player = AVPlayer(url: tone)
        player.play()
        try await Task.sleep(for: .seconds(6))
        let item = player.currentItem
        let found = "tone: status \(item?.status.rawValue ?? -1), playing \(player.timeControlStatus.rawValue), waits \(player.reasonForWaitingToPlay?.rawValue ?? "-"), at \(player.currentTime().seconds), error \(String(describing: item?.error)), outputs \(AVAudioSession.sharedInstance().currentRoute.outputs.map(\.portName))"
        print(found)
        let kept = XCTAttachment(string: found)
        kept.name = "tone"
        kept.lifetime = .keepAlways
        add(kept)
        return player.currentTime().seconds > 1
    }

    @MainActor
    func testTour() async throws {
        let sound = try await canPlay()
        let app = XCUIApplication()
        let pad = UIDevice.current.userInterfaceIdiom == .pad
        if pad { XCUIDevice.shared.orientation = .landscapeLeft }
        app.launch()

        func shot(_ name: String, after seconds: TimeInterval = 2) {
            Thread.sleep(forTimeInterval: seconds)
            let kept = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
            kept.name = (pad ? "pad-" : "phone-") + name
            kept.lifetime = .keepAlways
            add(kept)
        }
        func tap(_ label: String, within seconds: TimeInterval = 15) {
            let button = app.buttons[label].firstMatch
            guard button.waitForExistence(timeout: seconds) else { return XCTFail("there's no “\(label)”") }
            button.tap()
        }

        shot("1-home", after: 12)
        tap("Search")
        shot("2-search", after: 5)
        tap("Library")
        shot("3-library")
        tap("Turntable")
        shot("4-turntable", after: 6)

        tap("Home")
        let source = app.buttons.matching(NSPredicate(format: "label CONTAINS 'Bandcamp'")).firstMatch
        XCTAssert(source.waitForExistence(timeout: 5), "there's no switch to Bandcamp")
        source.tap()
        shot("5-bandcamp", after: 12)
        // The first record, right of the sidebar on a tablet.
        app.coordinate(withNormalizedOffset: CGVector(dx: pad ? 0.32 : 0.25, dy: 0.32)).tap()
        shot("6-album", after: 8)
        tap("Put on the turntable")
        shot("7-playing", after: 15)
        let pause = app.buttons["Pause"].firstMatch
        guard pause.waitForExistence(timeout: 20) else { return XCTFail("nothing plays") }

        // The song's name in the mini player, on the button's height.
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.4, dy: pause.frame.midY / app.frame.height)).tap()
        shot("8-player", after: 3)
        let place = app.descendants(matching: .any)["Position in the song"].firstMatch
        let before = place.exists ? place.value as? String : nil
        shot("9-player-later", after: 6)
        let after = place.exists ? place.value as? String : nil
        XCTAssertNotNil(after, "the player didn't open")
        XCTAssertEqual(app.state, .runningForeground)
        try XCTSkipUnless(sound, "this Mac plays no sound, so the song wasn't checked")
        XCTAssertNotEqual(before, after, "the song doesn't move on")
    }
}

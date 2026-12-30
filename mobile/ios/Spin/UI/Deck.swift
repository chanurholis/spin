import SwiftUI

/// How near the stylus a finger takes the arm.
private let grab: CGFloat = 34

/// The turntable, drawn to the sums the desktop's has (`deck_layout` in the core): the
/// platter turns while the motor is on, the arm goes where a finger takes it, and the song
/// under the stylus plays.
struct Deck: View {
    let room: CGSize
    let upright: Bool
    @Environment(Model.self) private var model
    @Environment(\.accessibilityReduceMotion) private var still
    @State private var motion = DeckMotion()
    @State private var held: Held?

    private enum Held: Equatable {
        case arm(angle: Float, grip: Float)
        case pitch
        /// A finger on nothing that moves.
        case nothing
    }

    var body: some View {
        let table = model.turntable!
        let l = deckLayout(roomWidth: Float(room.width), roomHeight: Float(room.height), upright: upright)
        let size = recordSize(sevenInch: table.sevenInch)
        ZStack(alignment: .topLeading) {
            Canvas { context, _ in plinth(&context, l, table, size) }
            TimelineView(.animation) { time in
                let (turn, arm) = motion.at(time.date, table: table, layout: l, held: heldAngle)
                ZStack(alignment: .topLeading) {
                    if let record = table.record {
                        let across = CGFloat(l.platterRadius * size.label * 2)
                        Cover(record.artwork, round: true)
                            .frame(width: across, height: across)
                            .rotationEffect(.degrees(still ? 0 : turn))
                            .position(x: CGFloat(l.platterX), y: CGFloat(l.platterY))
                    }
                    Canvas { context, _ in self.arm(&context, l, angle: CGFloat(arm), lifted: heldAngle != nil || !table.down) }
                }
            }
            .contentShape(.rect)
            .gesture(drag(l, table))
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(tr("deck_tonearm"))
            .accessibilityValue(table.down ? "\(Int(table.place * 100))%" : tr("deck_lift"))
            .accessibilityAdjustableAction { table.lower(at: min(max(table.place + ($0 == .increment ? 0.05 : -0.05), 0), 1)) }
            keys(l, table)
            pitch(l, table)
        }
        .frame(width: CGFloat(l.width), height: CGFloat(l.height))
        // A turntable's arm is on the right in every language.
        .environment(\.layoutDirection, .leftToRight)
        .sensoryFeedback(.impact(weight: .medium), trigger: table.down)
        .sensoryFeedback(.selection, trigger: table.fast)
    }

    private var heldAngle: Float? {
        if case .arm(let angle, _) = held { angle } else { nil }
    }

    // MARK: Fingers

    private func drag(_ l: DeckLayout, _ table: Turntable) -> some Gesture {
        DragGesture(minimumDistance: 0)
            .onChanged { finger in
                let at = finger.location
                func angle(_ p: CGPoint) -> Float { atan2(Float(p.y) - l.pivotY, Float(p.x) - l.pivotX) }
                if held == nil {
                    let from = finger.startLocation
                    let tip = CGPoint(x: CGFloat(l.pivotX + cos(motion.arm) * l.armLength), y: CGFloat(l.pivotY + sin(motion.arm) * l.armLength))
                    if hypot(from.x - tip.x, from.y - tip.y) < grab {
                        held = .arm(angle: motion.arm, grip: motion.arm - angle(from))
                    } else {
                        held = onFader(l, from) ? .pitch : .nothing
                    }
                }
                switch held {
                case .arm(_, let grip): held = .arm(angle: armReach(layout: l, sevenInch: table.sevenInch, angle: angle(at) + grip), grip: grip)
                case .pitch: table.set(pitch: faderPitch(along: alongFader(l, at)))
                default: break
                }
            }
            .onEnded { _ in
                if let angle = heldAngle {
                    if table.record != nil, let place = stylusPlace(layout: l, sevenInch: table.sevenInch, angle: angle) {
                        table.lower(at: place)
                    } else {
                        table.lift()
                    }
                }
                held = nil
            }
    }

    private func onFader(_ l: DeckLayout, _ p: CGPoint) -> Bool {
        let (x, y) = (Float(p.x), Float(p.y))
        return l.upright
            ? abs(y - l.faderY0) < 24 && x > l.faderX0 - 14 && x < l.faderX1 + 14
            : abs(x - l.faderX0) < 26 && y > l.faderY0 - 14 && y < l.faderY1 + 14
    }

    private func alongFader(_ l: DeckLayout, _ p: CGPoint) -> Float {
        let along = l.upright ? (Float(p.x) - l.faderX0) / (l.faderX1 - l.faderX0) : (Float(p.y) - l.faderY0) / (l.faderY1 - l.faderY0)
        return min(max(along, 0), 1)
    }

    // MARK: What it looks like

    private func circle(_ c: CGPoint, _ r: CGFloat) -> Path { Path(ellipseIn: CGRect(x: c.x - r, y: c.y - r, width: 2 * r, height: 2 * r)) }

    private func plinth(_ context: inout GraphicsContext, _ l: DeckLayout, _ table: Turntable, _ size: RecordSize) {
        let r = CGFloat(l.platterRadius)
        let c = CGPoint(x: CGFloat(l.platterX), y: CGFloat(l.platterY))
        let whole = CGRect(x: 0, y: 0, width: CGFloat(l.width), height: CGFloat(l.height))
        context.fill(Path(roundedRect: whole, cornerRadius: 18), with: .linearGradient(Gradient(colors: [Color(hex: 0x2C2C33), Color(hex: 0x17171B)]), startPoint: .zero, endPoint: CGPoint(x: 0, y: whole.maxY)))
        context.fill(circle(c, r + 1), with: .color(.black.opacity(0.5)))
        context.fill(circle(c, r), with: .color(Color(hex: 0x8C8C8C)))
        // The strobe's dots round the platter, lit every other one while the motor is on.
        for i in 0..<96 {
            let a = CGFloat(i) / 96 * 2 * .pi
            let dot = CGPoint(x: c.x + cos(a) * r * 0.975, y: c.y + sin(a) * r * 0.975)
            context.fill(circle(dot, 1.1), with: .color(Color(hex: table.motor && i % 2 == 0 ? 0xFF5A4A : 0x5C5C5C)))
        }
        context.fill(circle(c, r * 0.95), with: .color(Color(hex: 0x1A1A1E)))
        guard table.record != nil else {
            // The mat's rings.
            for i in 1...5 { context.stroke(circle(c, r * 0.95 * CGFloat(i) / 6), with: .color(.white.opacity(0.04)), lineWidth: 1) }
            return
        }
        let black = Color(hex: 0x0B0B0D)
        let outer = r * CGFloat(size.edge) - 3
        let inner = r * CGFloat(size.runOut)
        context.fill(circle(c, r * CGFloat(size.edge)), with: .color(black))
        for (k, groove) in stride(from: inner, to: outer, by: 1.7).enumerated() {
            context.stroke(circle(c, groove), with: .color(.white.opacity(0.02 + Double(k * 7 % 5) * 0.008)), lineWidth: 0.55)
        }
        for gap in recordGaps(durations: table.durations) {
            context.stroke(circle(c, outer - (outer - inner) * CGFloat(gap)), with: .color(black), lineWidth: 2.2)
        }
        // The light's two streaks across the grooves; they stand still while the record turns.
        let clear = Color.white.opacity(0), light = Color.white.opacity(0.13)
        let sheen = Gradient(stops: [
            .init(color: clear, location: 0.06), .init(color: light, location: 0.13), .init(color: clear, location: 0.20),
            .init(color: clear, location: 0.56), .init(color: light, location: 0.63), .init(color: clear, location: 0.70),
        ])
        context.fill(circle(c, outer), with: .conicGradient(sheen, center: c))
    }

    private func arm(_ context: inout GraphicsContext, _ l: DeckLayout, angle: CGFloat, lifted: Bool) {
        let r = CGFloat(l.platterRadius)
        let pivot = CGPoint(x: CGFloat(l.pivotX), y: CGFloat(l.pivotY))
        func along(_ from: CGPoint, _ angle: CGFloat, _ by: CGFloat) -> CGPoint { CGPoint(x: from.x + cos(angle) * by, y: from.y + sin(angle) * by) }
        func line(_ from: CGPoint, _ to: CGPoint, _ width: CGFloat, _ color: Color) {
            var path = Path()
            path.move(to: from)
            path.addLine(to: to)
            context.stroke(path, with: .color(color), lineWidth: width)
        }
        let tip = along(pivot, angle, CGFloat(l.armLength))
        // The headshell is turned inward, as an S-shaped arm's.
        let shell = angle - 0.38
        let neck = along(tip, shell, -r * 0.13)
        let back = along(pivot, angle, -r * 0.2)
        // The shadow falls further from a lifted arm.
        let fall: CGFloat = lifted ? 8 : 2.5
        func shadow(_ p: CGPoint) -> CGPoint { CGPoint(x: p.x + fall, y: p.y + 1.4 * fall) }
        context.fill(circle(CGPoint(x: CGFloat(l.platterX), y: CGFloat(l.platterY)), 3.4), with: .color(Color(hex: 0xCFCFCF)))
        context.fill(circle(pivot, r * 0.15), with: .color(Color(hex: 0x222225)))
        line(shadow(back), shadow(neck), 6, .black.opacity(0.35))
        line(along(pivot, angle, -r * 0.1), along(pivot, angle, -r * 0.3), r * 0.11, Color(hex: 0x3F3F45))
        line(back, neck, 4.6, Color(hex: 0xB8B8BB))
        line(neck, tip, r * 0.07, Color(hex: 0x2D2D31))
        line(along(tip, shell, -r * 0.045), tip, r * 0.075, Color(hex: 0xD7263D))
        context.fill(circle(pivot, r * 0.07), with: .color(Color(hex: 0x707074)))
        context.fill(circle(pivot, r * 0.045), with: .color(Color(hex: 0xBCBCBE)))
    }

    @ViewBuilder
    private func keys(_ l: DeckLayout, _ table: Turntable) -> some View {
        let left = CGFloat(l.height) * 0.05
        let places: [(x: CGFloat, width: CGFloat)] = l.upright
            ? [(16, 112), (136, 46), (188, 46), (CGFloat(l.width) - 74, 58)]
            : [(left, 104), (left + 112, 44), (left + 162, 44), (left + 212, 54)]
        key(l, places[0], tr("deck_start_stop"), on: table.motor) { table.startStop() }
        key(l, places[1], "33", on: !table.fast) { table.turn(fast: false) }
        key(l, places[2], "45", on: table.fast) { table.turn(fast: true) }
        key(l, places[3], tr(table.down ? "deck_lift" : "deck_lower"), on: !table.down) { table.liftOrLower() }
    }

    private func key(_ l: DeckLayout, _ place: (x: CGFloat, width: CGFloat), _ text: String, on: Bool, press: @escaping () -> Void) -> some View {
        Button(action: press) {
            HStack(spacing: 5) {
                Circle().fill(Color(hex: on ? 0xFF5A4A : 0x5A5A60)).frame(width: 5)
                Text(text).font(.system(size: 11, weight: .semibold)).foregroundStyle(Color(hex: 0xE9E8EA)).lineLimit(1).minimumScaleFactor(0.7)
            }
            .padding(.horizontal, 3)
            .frame(width: place.width, height: 42)
            .background(Color(hex: 0x38383E), in: .rect(cornerRadius: 7))
        }
        .buttonStyle(DeckKey())
        .accessibilityAddTraits(on ? .isSelected : [])
        .position(x: place.x + place.width / 2, y: CGFloat(l.keysY))
    }

    @ViewBuilder
    private func pitch(_ l: DeckLayout, _ table: Turntable) -> some View {
        let along = CGFloat(faderAlong(pitch: table.pitch))
        let shown = (table.pitch < 0 ? "−" : "+") + String(format: "%.1f%%", abs(table.pitch) * 100)
        let from = CGPoint(x: CGFloat(l.faderX0), y: CGFloat(l.faderY0)), to = CGPoint(x: CGFloat(l.faderX1), y: CGFloat(l.faderY1))
        let knob = CGPoint(x: from.x + (to.x - from.x) * along, y: from.y + (to.y - from.y) * along)
        // Drawn here, dragged on the canvas under it: only VoiceOver sets it here.
        Group {
            Capsule().fill(Color(hex: 0x0B0B0D))
                .frame(width: max(5, to.x - from.x), height: max(5, to.y - from.y))
                .position(x: (from.x + to.x) / 2, y: (from.y + to.y) / 2)
            RoundedRectangle(cornerRadius: 4).fill(Color(hex: 0xD2D2D5))
                .overlay { Rectangle().fill(Color(hex: 0xD7263D)).frame(width: l.upright ? 1.5 : 24, height: l.upright ? 26 : 1.5) }
                .frame(width: l.upright ? 14 : 24, height: l.upright ? 26 : 14)
                .position(knob)
            Text(shown)
                .font(.system(size: 11, weight: .medium).monospacedDigit())
                .foregroundStyle(Color(hex: 0xC9C8CC))
                .position(x: l.upright ? 42 : from.x, y: l.upright ? from.y : from.y - 23)
        }
        .allowsHitTesting(false)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(tr("deck_pitch"))
        .accessibilityValue(shown)
        .accessibilityAdjustableAction { table.set(pitch: faderPitch(along: min(max(Float(along) + ($0 == .increment ? 0.05 : -0.05), 0), 1))) }
    }
}

/// A key that goes down under a finger.
private struct DeckKey: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .offset(y: configuration.isPressed ? 1 : -1)
            .background(Color(hex: 0x0E0E11), in: .rect(cornerRadius: 7))
            .contentShape(.rect)
    }
}

/// Where the platter and the arm are, from one frame to the next.
@MainActor
private final class DeckMotion {
    private(set) var arm = armRest()
    private var degrees = 0.0
    /// Turns a second.
    private var speed = 0.0
    private var last: Date?

    func at(_ now: Date, table: Turntable, layout: DeckLayout, held: Float?) -> (turn: Double, arm: Float) {
        let passed = last.map { min(max(now.timeIntervalSince($0), 0), 0.1) } ?? 0
        last = now
        // It comes up to speed, and runs down, as a heavy platter does.
        let goal = table.motor ? Double(platterSpeed(rpm45: table.fast, pitch: table.pitch)) : 0
        speed += (goal - speed) * (1 - exp(-passed / 0.23))
        degrees = (degrees + speed * 360 * passed).truncatingRemainder(dividingBy: 360)
        let want = held ?? (table.down ? armAngle(layout: layout, sevenInch: table.sevenInch, place: table.place) : armRest())
        arm = held ?? arm + (want - arm) * Float(1 - exp(-passed / 0.12))
        return (degrees, arm)
    }
}

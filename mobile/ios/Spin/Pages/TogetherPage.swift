import SwiftUI

struct TogetherPage: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout

    var body: some View {
        let together = model.together!
        ScrollView {
            VStack(spacing: 20) {
                if together.active { room(together) } else { Start() }
            }
            .padding(.vertical, 12)
            .frame(maxWidth: 560)
            .frame(maxWidth: .infinity)
        }
        .navigationTitle(tr("nav_together"))
        .navigationBarTitleDisplayMode(.inline)
    }

    @ViewBuilder
    private func room(_ together: Together) -> some View {
        VStack(spacing: 14) {
            Text(together.code)
                .font(.system(size: 40, weight: .bold))
                .kerning(3)
                .foregroundStyle(palette.ink)
                .textSelection(.enabled)
            if !together.joined { Text(tr("together_connecting")).font(.subheadline).foregroundStyle(palette.dim) }
            HStack(spacing: 10) {
                Pill(tr("together_copy"), icon: "doc.on.doc") { UIPasteboard.general.string = together.code }
                ShareLink(item: tr("together_share_text", together.link)) {
                    Label(tr("together_invite"), systemImage: "square.and.arrow.up")
                        .font(.name)
                        .foregroundStyle(palette.onRed)
                        .padding(.horizontal, 20)
                        .frame(minHeight: 46)
                        .background(palette.red, in: .capsule)
                }
            }
        }
        if together.hosting {
            SettingCard {
                SwitchRow(title: tr("together_add"), on: Binding { together.add } set: { together.allow(add: $0) })
                SwitchRow(title: tr("together_control"), on: Binding { together.control } set: { together.allow(control: $0) })
            }
        }
        SettingCard {
            ForEach(together.members, id: \.id) { member in
                let what = [member.id == together.host ? tr("together_host") : nil, member.id == together.you ? tr("together_you") : nil].compactMap { $0 }.joined(separator: ", ")
                SettingRow(title: member.name, detail: what.isEmpty ? nil : what, icon: "person.crop.circle", end: { EmptyView() })
            }
        }
        Pill(tr(together.hosting ? "together_end" : "together_leave")) { together.leave() }
    }
}

private struct Start: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @Environment(\.frame) private var layout
    @State private var typed = ""

    var body: some View {
        @Bindable var settings = model.settings
        VStack(alignment: .leading, spacing: 16) {
            Text(tr("together_intro")).font(.subheadline).foregroundStyle(palette.dim)
            VStack(alignment: .leading, spacing: 6) {
                Text(tr("together_name")).font(.detail).foregroundStyle(palette.dim)
                TextField(model.together.name, text: $settings.roomName).padding(.horizontal, 14).frame(minHeight: 46).background(palette.raised, in: .rect(cornerRadius: 10))
            }
            Pill(tr("together_start"), icon: "person.2.fill", main: true, wide: true) { model.together.create() }
            VStack(alignment: .leading, spacing: 6) {
                Text(tr("together_code")).font(.detail).foregroundStyle(palette.dim)
                HStack(spacing: 10) {
                    TextField("", text: $typed)
                        .textInputAutocapitalization(.characters)
                        .autocorrectionDisabled()
                        .padding(.horizontal, 14)
                        .frame(minHeight: 46)
                        .background(palette.raised, in: .rect(cornerRadius: 10))
                        .accessibilityLabel(tr("together_code"))
                    Pill(tr("together_join")) {
                        if let code = roomCode(typed: typed) { model.together.join(code) } else { model.say(tr("together_bad_code")) }
                    }
                    .disabled(typed.isEmpty)
                }
            }
            .padding(.top, 12)
        }
        .foregroundStyle(palette.ink)
        .padding(.horizontal, layout.gutter)
    }
}

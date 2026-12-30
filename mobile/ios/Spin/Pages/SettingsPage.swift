import SwiftUI

struct SettingsPage: View {
    @Environment(Model.self) private var model
    @Environment(\.palette) private var palette
    @State private var bandcampFirst = false
    @State private var listenbrainz: String?
    @State private var connecting = false

    private static let languages = contentLanguages()
    private static let countries = contentCountries()

    var body: some View {
        @Bindable var settings = model.settings
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 8) {
                account
                ShelfTitle(tr("settings_playback"))
                SettingCard {
                    SwitchRow(title: tr("settings_quality"), detail: tr("settings_quality_hint"), on: $settings.highQuality)
                    SwitchRow(title: tr("settings_loudness"), detail: tr("settings_loudness_hint"), on: $settings.loudness)
                    SwitchRow(title: tr("settings_autoplay"), detail: tr("settings_autoplay_hint"), on: $settings.autoplay)
                    SwitchRow(title: tr("settings_bandcamp_first"), detail: tr("settings_bandcamp_first_hint"), on: Binding { bandcampFirst } set: { on in
                        if (try? model.core.setBandcampFirst(on: on)) != nil { bandcampFirst = on }
                    })
                    SwitchRow(title: tr("settings_wifi_downloads"), on: $settings.wifiDownloads)
                }
                ShelfTitle(tr("settings_content"))
                SettingCard {
                    choice(tr("settings_content_language"), Self.languages, $settings.contentLanguage)
                    choice(tr("settings_content_country"), Self.countries, $settings.contentCountry)
                    SwitchRow(title: tr("settings_videos"), on: $settings.videos)
                    SwitchRow(title: tr("settings_restricted"), detail: tr("settings_restricted_hint"), on: $settings.restricted)
                }
                ShelfTitle(tr("settings_appearance"))
                SettingCard {
                    SettingRow(title: tr("settings_theme"), end: {
                        Picker(tr("settings_theme"), selection: $settings.look) {
                            ForEach(Look.allCases, id: \.self) { Text($0.title).tag($0) }
                        }
                        .labelsHidden()
                    })
                }
                ShelfTitle(tr("settings_connections"))
                SettingCard {
                    SettingRow(title: tr("settings_listenbrainz"), detail: listenbrainz, end: {
                        Button(tr(listenbrainz == nil ? "settings_connect" : "settings_disconnect")) {
                            if listenbrainz == nil {
                                connecting = true
                            } else {
                                model.core.disconnectListenbrainz()
                                listenbrainz = nil
                            }
                        }
                        .font(.name)
                        .frame(minHeight: 44)
                    })
                }
                ShelfTitle(tr("settings_about"))
                SettingCard {
                    SettingRow(title: "Spin", detail: tr("settings_version", Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""), end: { EmptyView() })
                    Link(destination: URL(string: "https://github.com/chanurholis/spin")!) {
                        SettingRow(title: tr("settings_source_code"), detail: tr("settings_license"), end: { Chevron() })
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.vertical, 8)
            .frame(maxWidth: 680)
            .frame(maxWidth: .infinity)
        }
        .navigationTitle(tr("nav_settings"))
        .navigationBarTitleDisplayMode(.inline)
        .onAppear {
            bandcampFirst = model.core.bandcampFirst()
            listenbrainz = model.core.listenbrainzUser()
        }
        .onChange(of: settings.highQuality) { _, on in model.core.setHighQuality(on: on) }
        .onChange(of: settings.loudness) { model.playback.loudnessChanged() }
        // Pages loaded in another language, or with explicit songs, aren't right any more.
        .onChange(of: [settings.contentLanguage, settings.contentCountry, "\(settings.restricted)"]) {
            settings.apply(to: model.core)
            model.account.changed()
        }
        .askText(tr("settings_listenbrainz"), label: tr("settings_listenbrainz_token"), action: tr("settings_connect"), shown: $connecting) { token in
            model.attempt { listenbrainz = try await model.core.connectListenbrainz(server: "", token: token) }
        }
    }

    private var account: some View {
        SettingCard {
            if model.account.signedIn {
                let info = model.account.info
                SettingRow(title: info?.name ?? tr("settings_account"), detail: info?.premium == true ? tr("settings_premium") : nil, icon: "person.crop.circle", end: {
                    if let photo = info?.photo { Cover(photo, round: true).frame(width: 36) }
                })
                SettingRow(tr("sign_out"), icon: "rectangle.portrait.and.arrow.right") { model.account.signOut() }
            } else {
                SettingRow(tr("sign_in_title"), detail: tr("library_sign_in"), icon: "person.crop.circle") { model.nav.sheet = .signIn }
            }
            SettingRow(tr("nav_together"), icon: "person.2") { model.nav.open(.together) }
        }
    }

    /// One of the list, which the phone's own `id-ID` or `pt-BR` may stand for.
    private func choice(_ title: String, _ all: [CodeName], _ chosen: Binding<String>) -> some View {
        let now = all.first { $0.code.lowercased() == chosen.wrappedValue.lowercased() }
            ?? all.first { $0.code.lowercased() == chosen.wrappedValue.prefix { $0 != "-" }.lowercased() }
        return SettingRow(title: title, end: {
            Picker(title, selection: Binding { now?.code ?? "" } set: { chosen.wrappedValue = $0 }) {
                if now == nil { Text(chosen.wrappedValue).tag("") }
                ForEach(all, id: \.code) { Text($0.name).tag($0.code) }
            }
            .labelsHidden()
        })
    }
}

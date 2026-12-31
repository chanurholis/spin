# Spin for iOS and Android

Two native apps over one Rust core. What they do and why is in [`docs/mobile/PRD.md`](../docs/mobile/PRD.md) (Indonesian); [`docs/mobile/mockup`](../docs/mobile/mockup/index.html) is the design to click through in a browser.

> [!IMPORTANT]
> The Android app builds and was tried in an emulator, not yet on a phone. The iOS app has never been compiled: its Swift code was only parsed, so expect to fix some compiler errors on the first build.

| Folder | |
| --- | --- |
| `core/` | The crate `spin-core`: the desktop app's own modules (`../src`, by `#[path]`) behind an API for phones, made with [UniFFI](https://mozilla.github.io/uniffi-rs/) |
| `ios/` | SwiftUI and AVFoundation, iOS 17 and later |
| `android/` | Jetpack Compose and Media3, Android 8 (API 26) and later |
| `strings/` | The texts only the phones have, and which of the desktop's they use |
| `tools/` | Writes the texts, the icons and the bindings |

## Setting up a Mac

Install [Rust](https://rustup.rs/), then for iOS:

- Xcode 16.3 or later, opened once so that it installs its parts
- [XcodeGen](https://github.com/yonaskolb/XcodeGen): `brew install xcodegen`

and for Android:

- [Android Studio](https://developer.android.com/studio) that supports the plugin version in `android/gradle/libs.versions.toml`, with the Android SDK Platform 37.1 and the newest NDK (Settings › Languages & Frameworks › Android SDK › SDK Tools)
- [cargo-ndk](https://github.com/bbqsrc/cargo-ndk): `cargo install cargo-ndk`
- `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`

## iOS

```sh
cd mobile/ios
sh setup.sh          # writes the bindings and Spin.xcodeproj
open Spin.xcodeproj
```

Put your team's ID in `Local.xcconfig`, which `setup.sh` makes and Git ignores. If somebody else has registered the bundle identifier, change it in `project.yml`. Then pick a phone or a simulator and run. Xcode builds the core first (`core.sh`), which takes some minutes the first time.

Run `setup.sh` again after a change to the core's API, to `project.yml`, or to which Swift files there are. Change `project.yml`, not the project: it's written anew each time.

### Without a Mac that runs Xcode 16.3

`codemagic.yaml`, at the repository's root, builds the app on a Mac rented by the minute from [Codemagic](https://codemagic.io/), which has some free minutes each month. Add the repository there and start `iOS app, unsigned` by hand: nothing starts it by itself.

The result is `Spin.ipa`, which has no signature. A tool such as [Sideloadly](https://sideloadly.io/) signs it with your Apple account and puts it on an iPhone over USB. With a free account it stops opening after seven days, and you install it again; what's in the app stays if you install over it. On the phone, turn on Settings › Privacy & Security › Developer Mode, and trust your account under General › VPN & Device Management.

`iOS app, tried in simulators` goes through the app on a phone and a tablet and leaves a picture of each page.

`check.sh`, `unsigned.sh` and `tour.sh` in `mobile/ios` are what they run. They work on any Mac after `setup.sh`.

## Android

Open `mobile/android` in Android Studio and run, or:

```sh
cd mobile/android
export ANDROID_HOME="$HOME/Library/Android/sdk"
./gradlew installDebug     # on a connected phone
```

Gradle builds the core and its bindings first. If `cargo ndk` doesn't find the NDK, set `ANDROID_NDK_HOME` to its folder.

For a signed release, make `mobile/android/keystore.properties` (Git ignores it) with `storeFile`, `storePassword`, `keyAlias` and `keyPassword`, and run `./gradlew assembleRelease`.

## The core

```sh
cd mobile/core
cargo test --test offline
cargo test --test online -- --ignored --nocapture   # asks YouTube Music and Bandcamp
cargo clippy --lib --bins --test offline --test online -- -D warnings
```

A change in one of the desktop's modules it uses (listed in `core/src/lib.rs`) can break it, so check it too. What those modules need from the rest of the desktop app is in `core/src/shim/`.

The core has its own `Cargo.lock`, and its version and the apps' (`ios/project.yml`, `android/app/build.gradle.kts`) follow the desktop's.

## Texts and icons

Add a text to `strings/en-US.ftl`, or map one of the desktop's in `strings/from-desktop.txt`, then run `python3 tools/strings.py`. `--check` says whether the written files are up to date. `tools/icons.py` writes the app icon, the Android drawables and the mockup's icons.

#!/bin/sh
# Builds the Rust core for what Xcode is building for: a phone, or this Mac's simulator.
# Xcode runs it before it compiles the app (project.yml).
set -eu
cd "$SRCROOT/../core"
PATH="$HOME/.cargo/bin:$PATH"
# The parts of the core that run on this Mac while it's built would be linked for the phone.
unset SDKROOT
# The C headers' place, which bindgen doesn't look up by itself.
BINDGEN_EXTRA_CLANG_ARGS="-isysroot $(xcrun --sdk "$PLATFORM_NAME" --show-sdk-path)"
export BINDGEN_EXTRA_CLANG_ARGS

set --
for arch in $ARCHS; do
    case $PLATFORM_NAME-$arch in
    iphoneos-arm64) target=aarch64-apple-ios ;;
    iphonesimulator-arm64) target=aarch64-apple-ios-sim ;;
    iphonesimulator-x86_64) target=x86_64-apple-ios ;;
    *) echo "error: the core isn't built for $PLATFORM_NAME $arch" >&2; exit 1 ;;
    esac
    # Always optimized: a debug build is too slow to solve YouTube's challenges.
    cargo build --release --lib --target "$target"
    set -- "$@" "target/$target/release/libspin_core.a"
done
out="$SRCROOT/Generated/$PLATFORM_NAME"
mkdir -p "$out"
lipo -create "$@" -output "$out/new.a"
# Xcode links again when the library is newer, so one that's the same stays.
if cmp -s "$out/new.a" "$out/libspin_core.a"; then rm "$out/new.a"; else mv "$out/new.a" "$out/libspin_core.a"; fi

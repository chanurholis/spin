#!/bin/sh
# Runs the app in simulators, a phone and a tablet, and leaves pictures of its pages in
# build/tour. Run setup.sh first. TABLET= leaves the tablet out.
set -eu
cd "$(dirname "$0")"
rm -rf build/tour build/tour.xcresult
mkdir -p build
# Booted first, so that they're still on afterwards.
xcrun simctl boot "${PHONE:-iPhone 17}" || true
status=0
set -- -destination "platform=iOS Simulator,name=${PHONE:-iPhone 17}"
tablet=${TABLET-iPad Air 11-inch (M4)}
[ -z "$tablet" ] || set -- "$@" -destination "platform=iOS Simulator,name=$tablet"
xcodebuild test -project Spin.xcodeproj -scheme Tour -derivedDataPath build/tour-data \
    "$@" \
    -parallel-testing-enabled NO -maximum-concurrent-test-simulator-destinations 1 \
    -resultBundlePath build/tour.xcresult ARCHS="$(uname -m)" >build/tour.log 2>&1 || status=$?
grep -E '(error|warning):|[Tt]est case|\*\* ' build/tour.log | sort -u | head -80 || true
[ "$status" = 0 ] || tail -30 build/tour.log
[ ! -d build/tour.xcresult ] || xcrun xcresulttool export attachments --path build/tour.xcresult --output-path build/tour || true
# What the app wrote down meanwhile, and what the system's player says of its songs.
for id in $(xcrun simctl list devices booted | grep -oE '[0-9A-F-]{36}'); do
    xcrun simctl spawn "$id" log show --last 6m --style compact --info \
        --predicate 'subsystem == "io.github.chanurholis.spin" OR (process == "Spin" AND messageType >= 16)' >"build/app-$id.log" 2>&1 || true
done
# The films of the tests are large, and the pictures say enough.
rm -f build/tour/*.mp4
exit "$status"

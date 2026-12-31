#!/bin/sh
# Runs the app in simulators, a phone and a tablet, and leaves pictures of its pages in
# build/tour. Run setup.sh first.
set -eu
cd "$(dirname "$0")"
rm -rf build/tour build/tour.xcresult
mkdir -p build
status=0
xcodebuild test -project Spin.xcodeproj -scheme Tour -derivedDataPath build/tour-data \
    -destination "platform=iOS Simulator,name=${PHONE:-iPhone 17}" \
    -destination "platform=iOS Simulator,name=${TABLET:-iPad Air 11-inch (M4)}" \
    -parallel-testing-enabled NO -maximum-concurrent-test-simulator-destinations 1 \
    -resultBundlePath build/tour.xcresult ARCHS="$(uname -m)" >build/tour.log 2>&1 || status=$?
grep -E '(error|warning):|Test Case|\*\* ' build/tour.log | sort -u | head -80 || true
[ "$status" = 0 ] || tail -30 build/tour.log
[ ! -d build/tour.xcresult ] || xcrun xcresulttool export attachments --path build/tour.xcresult --output-path build/tour || true
exit "$status"

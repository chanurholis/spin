#!/bin/sh
# Type-checks the Swift code without building the core. Run setup.sh first.
set -eu
cd "$(dirname "$0")"
mkdir -p build
find Spin -name '*.swift' >build/files.txt
status=0
xcrun --sdk iphoneos swiftc -typecheck -swift-version 5 -target arm64-apple-ios17.0 \
    -module-name Spin -parse-as-library -I Generated \
    @build/files.txt Generated/SpinCore.swift >build/check.log 2>&1 || status=$?
grep -E '(error|warning):' build/check.log | sort -u || true
exit "$status"

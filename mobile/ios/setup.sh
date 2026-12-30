#!/bin/sh
# Makes Spin.xcodeproj. Run it once, and again after the core's API, project.yml or the list
# of Swift files changed.
set -eu
cd "$(dirname "$0")"
PATH="$HOME/.cargo/bin:$PATH"
for tool in cargo rustup xcodegen xcrun; do
    command -v "$tool" >/dev/null || { echo "$tool is missing: see ../README.md" >&2; exit 1; }
done
(cd ../core && rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios)
mkdir -p Generated
sh ../tools/bindings.sh swift "$PWD/Generated"
# The name the Swift compiler looks for.
mv Generated/SpinCoreFFI.modulemap Generated/module.modulemap
[ -f Local.xcconfig ] || printf '// Your Apple developer team, from developer.apple.com/account: ten letters and digits.\nDEVELOPMENT_TEAM =\n' >Local.xcconfig
xcodegen generate
echo "Now open Spin.xcodeproj."

#!/bin/sh
# Builds build/Spin.ipa without a signature. A phone takes it only once it's signed with
# somebody's Apple account: see ../README.md. Run setup.sh first.
set -eu
cd "$(dirname "$0")"
mkdir -p build
if ! xcodebuild -project Spin.xcodeproj -target Spin -configuration Release -sdk iphoneos \
    SYMROOT="$PWD/build/products" OBJROOT="$PWD/build/objects" \
    CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO CODE_SIGN_IDENTITY= \
    build >build/xcodebuild.log 2>&1
then
    grep -E '(error|error\[E[0-9]+\]):|Undefined symbols|ld: ' -A6 build/xcodebuild.log | head -150
    tail -30 build/xcodebuild.log
    exit 1
fi
rm -rf build/Payload build/Spin.ipa
mkdir build/Payload
cp -R build/products/Release-iphoneos/Spin.app build/Payload/
(cd build && zip -qry Spin.ipa Payload)
ls -lh build/Spin.ipa

#!/bin/sh
# Writes the core's Swift or Kotlin bindings: bindings.sh <swift|kotlin> <folder>
# Both apps' builds run this. They're read out of a library built for this computer: the
# phones' own have had the symbols stripped that say what's in them.
set -eu
language=$1
out=$2
cd "$(dirname "$0")/../core"
# An IDE started from the Dock has no Cargo on its PATH, and Xcode's settings are for the
# phone, not for this computer.
PATH="$HOME/.cargo/bin:$PATH"
unset SDKROOT IPHONEOS_DEPLOYMENT_TARGET
cargo build --lib
cargo build --features bindgen --bin uniffi-bindgen
case $(uname) in Darwin) ext=dylib ;; *) ext=so ;; esac
target/debug/uniffi-bindgen generate --library "target/debug/libspin_core.$ext" --language "$language" --out-dir "$out" --no-format

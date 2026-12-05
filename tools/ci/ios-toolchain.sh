#!/bin/bash
# Fail before compiling Rust when the runner's Xcode cannot build for the phone.
set -euo pipefail
xcodebuild -version
sdk=$(xcrun --sdk iphoneos --show-sdk-version)
printf 'iPhoneOS SDK: %s\n' "$sdk"
major=${sdk%%.*}
# Build with a modern SDK (16 or newer); the deployment target is iOS 15.0.
if ! [[ "$major" =~ ^[0-9]+$ ]] || (( major < 16 )); then
  echo '::error::The selected iPhoneOS SDK must be 16 or newer. Check DEVELOPER_DIR and xcode-select.' >&2
  exit 1
fi

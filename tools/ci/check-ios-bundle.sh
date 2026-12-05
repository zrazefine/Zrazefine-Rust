#!/bin/bash
# Check the actual Mach-O deployment target; do not just rewrite Info.plist.
set -euo pipefail
app=${1:?pass an app bundle}
expected=${2:-15.0}
plist="$app/Info.plist"
actual=$(plutil -extract MinimumOSVersion raw "$plist")
executable=$(plutil -extract CFBundleExecutable raw "$plist")
test -f "$app/$executable"
test "$actual" = "$expected" || { echo "::error::Info.plist minimum $actual, expected $expected"; exit 1; }
xcrun vtool -show-build "$app/$executable" | tee /dev/stderr | python3 -c '
import re, sys
def version(value):
    parts = tuple(map(int, value.split(".")))
    return parts + (0,) * (3 - len(parts))
expected = version(sys.argv[1])
source = sys.stdin.read()
versions = re.findall(r"^\s*minos\s+(\d+(?:\.\d+)*)", source, re.M)
if not versions or any(version(v) > expected for v in versions):
    raise SystemExit(f"::error::Mach-O deployment target {versions} exceeds {sys.argv[1]} or is missing")
print("Mach-O deployment targets:", ", ".join(versions))
' "$expected"
echo "Verified bundle minimum: iOS $actual"

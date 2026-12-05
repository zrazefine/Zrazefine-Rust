#!/usr/bin/env python3
"""Verify public iOS brand surfaces; keep engine and third-party API names intact."""
from pathlib import Path
import plistlib

ROOT = Path(__file__).resolve().parents[2]

def read(path):
    return (ROOT / path).read_text(encoding="utf-8")

project = read("packaging/ios/project.yml")
assert "PRODUCT_BUNDLE_IDENTIFIER: com.zrazefine.minecraft" in project
assert "MARKETING_VERSION:" in project
assert "IPHONEOS_DEPLOYMENT_TARGET: 15.0" in project
with (ROOT / "packaging/ios/GameInfo.plist").open("rb") as stream:
    info = plistlib.load(stream)
assert info["CFBundleDisplayName"] == "ZRAZEFINE"
assert info["CFBundleName"] == "ZRAZEFINE"
assert info["MinimumOSVersion"] == "15.0"
pack = read("crates/horizon-client-render/src/pack_screen.rs")
assert "ZRAZEFINE/resourcepacks" in pack
assert "Horizon PE/resourcepacks" not in pack
assert 'format!("{brand} {} (Rust)"' in read("crates/horizon-client/src/title/draw.rs")
assert "ZRAZEFINE-iOS.ipa" in read(".github/workflows/ios.yml")
notes = read("crates/horizon-client/src/game/pocket/whats_new.rs")
assert 'format!("ZRAZEFINE / {}"' in notes
assert "What's new in {}" not in notes
print("ZRAZEFINE iOS public branding: OK")

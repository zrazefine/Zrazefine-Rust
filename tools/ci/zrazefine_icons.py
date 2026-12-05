#!/usr/bin/env python3
"""Build all iOS icon sizes from the ZRAZEFINE geometric mark, using only stdlib."""
import json
import re
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "packaging/ios/Assets.xcassets/AppIcon.appiconset"
POLY = [(225,250),(799,250),(799,340),(404,662),(799,662),(799,774),(225,774),(225,684),(620,362),(225,362)]

def inside(x, y):
    hit = False
    for a, b in zip(POLY, POLY[1:] + POLY[:1]):
        if (a[1] > y) != (b[1] > y) and x < (b[0]-a[0])*(y-a[1])/(b[1]-a[1])+a[0]:
            hit = not hit
    return hit

def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag+data) & 0xffffffff)

def render(n):
    rows = bytearray()
    for y in range(n):
        rows.append(0)
        for x in range(n):
            hits = sum(inside((x+(a+0.5)/2)*1024/n,(y+(b+0.5)/2)*1024/n) for a in range(2) for b in range(2))
            u = (x + 0.5) / n
            t = (y + 0.5) / n
            # A bright brushed-metal field gives the dark monogram a visible silhouette
            # even on a black iOS home screen. All artwork is opaque RGB.
            glow = max(0.0, 1.0 - ((u - 0.30) ** 2 + (t - 0.18) ** 2) * 2.2)
            background = 12 + 37 * glow
            # Monochrome glass: a silver rim, dark refractive center and specular band.
            band = max(0.0, 1.0 - abs(t - 0.30) * 7.5)
            reflection = max(0.0, 1.0 - abs(t - 0.75) * 10.0)
            foreground = min(255, 108 + 110 * band + 56 * reflection + 28 * (1.0 - u))
            v = round(background + (foreground - background) * hits / 4)
            rows.extend((v, v, v))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR",struct.pack(">IIBBBBB",n,n,8,2,0,0,0)) + chunk(b"IDAT",zlib.compress(rows,9)) + chunk(b"IEND",b"")

def main():
    names = {i["filename"] for i in json.loads((CATALOG/"Contents.json").read_text())["images"] if "filename" in i}
    for name in sorted(names):
        m = re.fullmatch(r"AppIcon-([\d.]+)@(\d)x\.png", name)
        if not m:
            raise ValueError(name)
        n = round(float(m[1])*int(m[2]))
        (CATALOG/name).write_bytes(render(n))
        print(f"ZRAZEFINE: {name} ({n}x{n})")

if __name__ == "__main__":
    main()

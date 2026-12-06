#!/usr/bin/env python3
"""Build all iOS icon sizes from the ZRAZEFINE geometric mark, using only stdlib."""
import json
import re
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "packaging/ios/Assets.xcassets/AppIcon.appiconset"
# Rounded monogram, identical geometry to the SVG mark.
def distance_sq(x, y, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay
    t = min(1.0, max(0.0, ((x - ax)*dx + (y - ay)*dy)/(dx*dx + dy*dy)))
    return (x - ax - t*dx)**2 + (y - ay - t*dy)**2

def inside(x, y):
    if not (210 <= x <= 814 and 242 <= y <= 782):
        return False
    return min(distance_sq(x,y,278,310,746,310),
               distance_sq(x,y,746,310,278,714),
               distance_sq(x,y,278,714,746,714)) <= 68**2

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
            # Frosted silver field, restrained highlights, dark glossy monogram.
            glow = max(0.0, 1.0 - ((u-.23)**2 + (t-.15)**2)*3.2)
            rim = max(0.0, 1.0 - 20*min(u, t, 1-u, 1-t))
            sweep = max(0.0, 1.0 - abs(t - (.72 - .58*u))*9)
            background = min(255, 205 + 27*glow + 18*rim + 9*sweep)
            shine = max(0.0, 1.0 - abs(t - .32)*8)
            foreground = 33 + 49*shine + 18*(1-u)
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

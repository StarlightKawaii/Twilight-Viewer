#!/usr/bin/env python3
"""Small original crescent/aperture mark, encoded with standard-library PNG."""
from pathlib import Path
import math
import struct
import zlib
import subprocess


def png(size: int) -> bytes:
    rows = bytearray()
    for y in range(size):
        rows.append(0)
        for x in range(size):
            px, py = (x + .5) / size - .5, (y + .5) / size - .5
            radius = math.hypot(px, py)
            alpha = max(0, min(255, round((.46 - radius) * size * 255)))
            colour = (29, 21, 57)
            moon = math.hypot(px + .09, py + .025) < .30 and math.hypot(px - .035, py - .10) > .27
            aperture = .16 < math.hypot(px - .095, py - .10) < .185
            if moon:
                colour = (225, 210, 255)
            if aperture:
                colour = (183, 146, 236)
            if abs(px - .205) + abs(py + .235) < .045:
                colour = (245, 222, 173)
            rows.extend((*colour, alpha))

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xffffffff)

    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


def write_brand(source: Path) -> list[Path]:
    brand = source / "assets/branding"
    brand.mkdir(parents=True, exist_ok=True)
    original = Path(__file__).resolve().parents[1] / "assets/twilight-icon.png"
    data = original.read_bytes() if original.exists() else png(256)
    written = []
    for path in sorted(brand.glob("*.png")):
        if path.name.startswith("twilight-"):
            continue
        path.write_bytes(data)
        written.append(path)
    logo = brand / "aurora-logo.png"
    if logo not in written:
        logo.write_bytes(data)
        written.append(logo)
    # Small toolbar glyph uses the moon and moth silhouettes from the app icon.
    svg = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
<rect width="64" height="64" rx="9" fill="#000"/>
<path d="M43 10C23 5 10 21 11 38s23 29 43 6C39 54 25 47 21 36S22 15 43 10Z" fill="#ddd5ff"/>
<path d="M12 36Q4 30 5 27Q13 27 15 32M17 21Q13 13 21 8Q22 16 17 21M31 50Q32 44 39 42Q38 49 31 50" fill="#b79aec"/>
<path d="M43 29Q43 23 51 21Q51 27 45 30Q51 27 53 33Q48 34 44 31Q42 37 39 35Q37 32 41 30Q37 31 35 27Q39 26 43 29Z" fill="#c1a1ff"/>
</svg>
"""
    for path in sorted(brand.glob("*.svg")):
        path.write_text(svg)
        written.append(path)
    if original.exists():
        # Normalize the icon's representation for the macOS ic10 container.
        # The original generated artwork is preserved in assets/.
        normalized = brand / "twilight-icon-1024.png"
        subprocess.run(["sips", "-z", "1024", "1024", str(original), "--out", str(normalized)],
                       check=True, stdout=subprocess.DEVNULL)
        written.append(normalized)
        large = normalized.read_bytes()
    else:
        large = png(1024)
    icon = brand / "twilight.icns"
    icon.write_bytes(b"icns" + struct.pack(">I", len(large) + 16) + b"ic10" + struct.pack(">I", len(large) + 8) + large)
    written.append(icon)
    return written

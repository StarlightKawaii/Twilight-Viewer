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
    svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><circle cx="128" cy="128" r="118" fill="#1d1539"/><path d="M 156 49 A 78 78 0 1 0 182 188 A 72 72 0 0 1 156 49" fill="#e1d2ff"/><circle cx="154" cy="154" r="44" fill="none" stroke="#b792ec" stroke-width="7"/></svg>\n'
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

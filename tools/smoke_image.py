"""Small PNG scene check with no optional image-library dependency."""
import struct
import zlib


def check_scene(path, region=(0.34, 0.12, 0.76, 0.70), require_colour=True):
    data = path.read_bytes()
    if data[:8] != b'\x89PNG\r\n\x1a\n':
        raise ValueError('Invalid PNG')
    pos, compressed = 8, bytearray()
    width = height = channels = 0
    while pos < len(data):
        size = struct.unpack('>I', data[pos:pos+4])[0]
        kind, body = data[pos+4:pos+8], data[pos+8:pos+8+size]
        if kind == b'IHDR':
            width, height, depth, colour, _, _, interlace = struct.unpack('>IIBBBBB', body)
            if depth != 8 or colour not in (2, 6) or interlace:
                raise ValueError('Unsupported scene PNG format')
            channels = 4 if colour == 6 else 3
        elif kind == b'IDAT':
            compressed.extend(body)
        pos += size + 12
    if width < 320 or height < 200:
        raise ValueError('Scene capture is too small')
    raw = zlib.decompress(compressed)
    stride = width * channels
    previous = bytearray(stride)
    offset, count, bright, colourful = 0, 0, 0, 0
    for y in range(height):
        kind = raw[offset]; offset += 1
        row = bytearray(raw[offset:offset+stride]); offset += stride
        for x in range(stride):
            a = row[x-channels] if x >= channels else 0
            b = previous[x]
            c = previous[x-channels] if x >= channels else 0
            if kind == 1: predict = a
            elif kind == 2: predict = b
            elif kind == 3: predict = (a+b)//2
            elif kind == 4:
                p = a+b-c
                ds = [abs(p-a), abs(p-b), abs(p-c)]
                predict = (a,b,c)[ds.index(min(ds))]
            elif kind == 0: predict = 0
            else: raise ValueError('Invalid PNG row filter')
            row[x] = (row[x] + predict) & 255
        # The central scene, excluding menus, chat and the minimap edges.
        if height*region[1] < y < height*region[3] and y % 5 == 0:
            for x in range(int(width*region[0]), int(width*region[2]), 5):
                rgb = row[x*channels:x*channels+3]
                count += 1
                bright += max(rgb) > 35
                colourful += max(rgb)-min(rgb) > 20 and max(rgb) > 45
        previous = row
    if not count or bright/count < 0.15 or (require_colour and colourful/count < 0.015):
        raise ValueError('Central world image is black or missing colour')
    return {'sampled': count, 'bright_fraction': bright/count, 'colour_fraction': colourful/count}

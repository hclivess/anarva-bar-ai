"""The map's own picture, for the live page (owner, 2026-12-26: "the map is a little bit ugly and blocky and colorless").

usage: python -P tools/map_picture.py <map name> <out.png> [maps dir]

Every BAR map archive (.sd7) carries the picture its author made of it: 1024 x 1024 colours, squeezed to a square whatever
the map's shape, packed as DXT1 (blocks of 4 x 4 dots: two colours and, for each dot, which mix of them). It is unpacked
here once a map, and the ground below the water line is tinted by its depth, since most authors' pictures leave the water
out. The page stretches it back to the map's shape. Needs numpy, PIL and py7zr, so it runs apart from the server, which
does without any of them."""
import os
import re
import struct
import sys

MAPS = r"C:\Hry\Beyond-All-Reason\data\maps"
SIDE = 1024   # dots along each edge of the packed picture: the map format's own size


def plain(name):
    """A map's name with only its letters and digits: the archive is `angel_crossing_1.5.1.sd7`, the map Angel Crossing 1.5.1."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def archive(name, maps=MAPS):
    """The archive that holds the map of this name, or None."""
    for f in sorted(os.listdir(maps)):
        if f.lower().endswith(".sd7") and plain(f[:-4]) == plain(name):
            return os.path.join(maps, f)
    return None


def dxt1(data, side=SIDE):
    """side x side x 3 colours (0-255) from their DXT1 blocks."""
    import numpy as np
    n = side // 4
    raw = np.frombuffer(data[:n * n * 8], dtype=np.dtype([("a", "<u2"), ("b", "<u2"), ("bits", "<u4")]))

    def rgb(c):
        c = c.astype(np.int32)
        return np.stack([(c >> 11 & 31) * 255 // 31, (c >> 5 & 63) * 255 // 63, (c & 31) * 255 // 31], -1)
    a, b = rgb(raw["a"]), rgb(raw["b"])
    four = (raw["a"] > raw["b"])[:, None]
    mix = np.stack([a, b, np.where(four, (2 * a + b) // 3, (a + b) // 2), np.where(four, (a + 2 * b) // 3, 0)], 1)
    which = np.stack([raw["bits"] >> (2 * i) & 3 for i in range(16)], 1).astype(np.int64)
    dots = mix[np.arange(len(raw))[:, None], which]
    return dots.reshape(n, n, 4, 4, 3).transpose(0, 2, 1, 3, 4).reshape(side, side, 3).astype(np.uint8)


def picture(smf, info=""):
    """The map's picture, its water tinted by depth, as a PIL image. mapinfo.lua may set other heights than the file's."""
    import numpy as np
    from PIL import Image
    mapx, mapy = struct.unpack_from("<ii", smf, 24)
    lo, hi, hptr, _type, _tiles, mini = struct.unpack_from("<ffiiii", smf, 44)
    for m in re.finditer(r"\b(min|max)height\s*=\s*(-?[\d.]+)", info, re.I):
        lo, hi = (float(m[2]), hi) if m[1].lower() == "min" else (lo, float(m[2]))
    img = dxt1(smf[mini:mini + SIDE * SIDE // 2]).astype(np.float32)
    h = np.frombuffer(smf, dtype="<u2", count=(mapx + 1) * (mapy + 1), offset=hptr).reshape(mapy + 1, mapx + 1)
    h = lo + h.astype(np.float32) * (hi - lo) / 65536
    h = np.asarray(Image.fromarray(h).resize((SIDE, SIDE), Image.BILINEAR))
    if (h < 0).any():
        deep = np.clip(h / min(-1.0, float(h.min())), 0, 1)[..., None]
        blue = np.array([38, 92, 128], np.float32) * (1 - .55 * deep)
        k = np.where(h[..., None] < 0, .45 + .4 * deep, 0)
        img = img * (1 - k) + blue * k
    return Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))


def main():
    name, out = sys.argv[1], sys.argv[2]
    path = archive(name, *sys.argv[3:4])
    if not path:
        sys.exit(f"no archive for {name}")
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from analyze_maps import read_archive
    files, smf, info = read_archive(path)
    img = picture(files[smf], files[info].decode("utf-8", "replace") if info else "")
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    img.save(out + ".part", "PNG")
    os.replace(out + ".part", out)
    print(out, img.size)


if __name__ == "__main__":
    main()

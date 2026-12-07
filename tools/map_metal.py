"""The map's metal as a player sees it: the metal layer read from the map archive (unitsync), BAR's own spot finder run
on it (common/upgets/api_resource_spot_finder.lua, GetSpotsMetal: patches of metal squares touching across rows, each
patch's spot at the middle of its box; any patch longer than 6 extractor radii makes the map a metal map, mex_count -1),
and the same-map players' extractor places set against those spots.

    python -I tools/map_metal.py "Comet Catcher Remake 1.8" [--radius 120] [--near x,z]
    python -I tools/map_metal.py "Comet Catcher Remake 1.8" --tape-out runs/vs113/g00/tape_0.txt <copy.txt>

`--tape-out` writes a copy of a tape recorded before the AI read the layer (before 2026-12-07) with the layer's answer
added (`Map_getResourceMapRaw 0 1 <n>`, the same bytes the engine reads from the map archive), so the in-memory game
can run the current code on it; the recorded tape itself is left as it is.

It answers: does the engine's spot list (`Map_getResourceMapSpotsPositions`, what the AI reads) match what a player
builds on? Written 2026-12-07 when 53 of the Comet Catcher winner's 66 extractors had no engine spot within 48.
"""
import argparse
import ctypes
import glob
import math
import os
import sqlite3
import sys

BAR = r"C:\Hry\Beyond-All-Reason\data"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SQ = 16  # a metal map square: 2 x 8 elmos (engine fact, METAL_MAP_SQUARE_SIZE)


def unitsync():
    eng = sorted(glob.glob(os.path.join(BAR, "engine", "*", "unitsync.dll")))[-1]
    os.environ["SPRING_DATADIR"] = BAR
    os.add_dll_directory(os.path.dirname(eng))
    us = ctypes.CDLL(eng)
    us.Init.argtypes = [ctypes.c_bool, ctypes.c_int]
    us.Init(False, 0)
    us.GetMapCount()
    return us


def metal_layer(us, name):
    w, h = ctypes.c_int(), ctypes.c_int()
    n = name.encode()
    us.GetInfoMapSize.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_int), ctypes.POINTER(ctypes.c_int)]
    if not us.GetInfoMapSize(n, b"metal", ctypes.byref(w), ctypes.byref(h)):
        sys.exit(f"no metal layer for {name!r}")
    buf = (ctypes.c_ubyte * (w.value * h.value))()
    us.GetInfoMap.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p, ctypes.c_int]
    us.GetInfoMap(n, b"metal", buf, 1)
    return w.value, h.value, bytes(buf)


def patches(w, h, m):
    """BAR's grouping: metal squares joined when they touch in a row or across rows (diagonals included)."""
    seen = bytearray(w * h)
    out = []
    for i in range(w * h):
        if not m[i] or seen[i]:
            continue
        stack, cells = [i], []
        seen[i] = 1
        while stack:
            j = stack.pop()
            cells.append(j)
            x, z = j % w, j // w
            for dz in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    xx, zz = x + dx, z + dz
                    if 0 <= xx < w and 0 <= zz < h:
                        k = zz * w + xx
                        if m[k] and not seen[k]:
                            seen[k] = 1
                            stack.append(k)
        xs = [c % w for c in cells]
        zs = [c // w for c in cells]
        out.append({
            "x": (min(xs) + max(xs) + 1) * SQ / 2, "z": (min(zs) + max(zs) + 1) * SQ / 2,
            "w": (max(xs) - min(xs) + 1) * SQ, "h": (max(zs) - min(zs) + 1) * SQ,
            "squares": len(cells), "worth": sum(m[c] for c in cells),
        })
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("map")
    ap.add_argument("--radius", type=float, default=None, help="extractor radius (default: from a tape of this map)")
    ap.add_argument("--near", default=None, help="x,z: list the patches nearest this point")
    ap.add_argument("--tape-out", nargs=2, metavar=("TAPE", "COPY"), help="copy a tape with the metal layer added")
    a = ap.parse_args()
    us = unitsync()
    w, h, m = metal_layer(us, a.map)
    ps = patches(w, h, m)
    if a.tape_out:
        src, dst = a.tape_out
        src = os.path.join(ROOT, src) if not os.path.isabs(src) else src
        text = open(src, encoding="utf-8", errors="surrogateescape").read()
        if "Map_getResourceMapRaw" in text:
            sys.exit(f"{src} already holds the layer")
        ids = [int(l.split(" ", 2)[1]) for l in text.splitlines() if l.startswith("D ") and l.split(" ", 2)[1].isdigit()]
        i = max(ids, default=0) + 1
        n = w * h
        nl, tab = chr(10), chr(9)
        with open(dst, "w", encoding="utf-8", errors="surrogateescape", newline=nl) as f:
            f.write(text if text.endswith(nl) else text + nl)
            f.write(f"D {i} Map_getResourceMapRaw 0 1 {n}{nl}")
            f.write(f"K {i} 1 a{' '.join(str(v) for v in m)}{tab}n{n}{nl}")
        print(f"{dst}: {src} with the metal layer ({w}x{h}) as D {i}")
    r = a.radius or 120.0
    longest = max((max(p["w"], p["h"]) for p in ps), default=0)
    metal_map = longest > 6 * r
    print(f"{a.map}: metal layer {w}x{h} squares, {sum(1 for v in m if v)} with metal, {len(ps)} patches; "
          f"longest {longest:.0f} against 6 x radius {6 * r:.0f}: "
          + ("a METAL MAP (BAR: mex_count -1, extractors anywhere on metal)" if metal_map else "spots (BAR publishes mex_count)"))
    db = sqlite3.connect(os.path.join(ROOT, "runs", "replays.db"))
    places = db.execute(
        "select distinct x,z from built b join replays r on r.id=b.replay_id where r.map=? and unit in ('armmex','cormex')",
        (a.map,)).fetchall()
    if places:
        d = [min(math.hypot(x - p["x"], z - p["z"]) for p in ps) for x, z in places]
        d.sort()
        on = sum(1 for (x, z) in places if m[min(h - 1, int(z // SQ)) * w + min(w - 1, int(x // SQ))])
        print(f"players' extractor places {len(places)}: on a metal square {on}; to the nearest patch middle "
              f"median {d[len(d) // 2]:.0f}, max {d[-1]:.0f}")
    if a.near:
        nx, nz = map(float, a.near.split(","))
        for p in sorted(ps, key=lambda p: math.hypot(p["x"] - nx, p["z"] - nz))[:8]:
            print(f"  patch ({p['x']:.0f},{p['z']:.0f}) {p['w']:.0f}x{p['h']:.0f} squares={p['squares']} worth={p['worth']}")


if __name__ == "__main__":
    main()

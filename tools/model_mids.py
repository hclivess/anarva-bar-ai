"""Write each unit model's middle, radius and height from its header into `ref/game/models.txt`, for the world in memory.

The engine aims a builder's arm, and answers a unit's place, from its middle (Recoil `CSolidObject::midPos`: the model's
`relMidPos`). A tape shows the middle only of what we saw standing still near the start, so memory had none for BARb's
commander: its arm was aimed from its feet, and its first extractor in v1a21 was begun 210 frames late (world gate).
An S3O model's header holds the numbers: magic (12 bytes), version, radius, height, mid x, y, z (`S3OParser`).

    python -I tools/model_mids.py ["Beyond All Reason test-32189-2da8472"]

Lines: `<model path, lower case> <mid x> <mid y> <mid z> <radius> <height>`.
"""
import gzip
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from game_files import DATA, files, package  # noqa: E402

GAME = sys.argv[1] if len(sys.argv) > 1 else "Beyond All Reason test-32189-2da8472"
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ref", "game", "models.txt")

lines = []
for name, md5, size in files(package(GAME)):
    n = name.lower()
    if not (n.startswith("objects3d/") and n.endswith(".s3o")):
        continue
    with gzip.open(f"{DATA}/pool/{md5[:2]}/{md5[2:]}.gz") as fh:
        head = fh.read(36)
    if head[:12] != b"Spring unit\x00":
        continue
    _, radius, height, mx, my, mz = struct.unpack("<i5f", head[12:36])
    lines.append(f"{n[len('objects3d/'):]} {mx:g} {my:g} {mz:g} {radius:g} {height:g}")
with open(OUT, "w", encoding="utf-8") as o:
    o.write("\n".join(sorted(lines)) + "\n")
print(f"{len(lines)} models -> {os.path.abspath(OUT)}")

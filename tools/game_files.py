"""Extract a game's files from BAR's rapid store (the engine's VFS), for what runs outside the engine.

BARb started with `game_config=1` (every real game's setup) reads its configs and scripts from the game archive
(`LuaRules/Configs/BARb/stable/...`), not from its install: the in-memory game hosting BARb (`examples/play.rs --barb`)
answers its file questions from the files extracted here (owner, 2026-12-09: "why do you not play against barb too in
memory?").

    python -I tools/game_files.py "Beyond All Reason test-32189-2da8472" LuaRules/Configs/BARb [out]

The rapid store: `rapid/<repo>/versions.gz` maps the game's name to its package (`packages/<md5>.sdp`, gzipped records:
name length, name, md5, crc32, size), each file in `pool/<md5[:2]>/<md5[2:]>.gz`.
"""
import glob
import gzip
import os
import struct
import sys

DATA = "C:/Hry/Beyond-All-Reason/data"


def package(game):
    for v in glob.glob(f"{DATA}/rapid/*/*/versions.gz"):
        for line in gzip.open(v, "rt", encoding="utf-8", errors="replace"):
            f = line.rstrip("\n").split(",")
            if len(f) >= 4 and f[3] == game:
                return f"{DATA}/packages/{f[1]}.sdp"
    raise SystemExit(f"no package for {game!r}")


def files(sdp):
    d = gzip.open(sdp).read()
    i = 0
    while i < len(d):
        n = d[i]
        name = d[i + 1:i + 1 + n].decode("utf-8", "replace")
        i += 1 + n
        md5 = d[i:i + 16].hex()
        size = struct.unpack(">I", d[i + 20:i + 24])[0]
        i += 24
        yield name, md5, size


def held(md5):
    """A file's bytes out of the game's pool, by the sum `files` gives."""
    with gzip.open(f"{DATA}/pool/{md5[:2]}/{md5[2:]}.gz") as fh:
        return fh.read()


def main():
    game, prefix = sys.argv[1], sys.argv[2].lower().rstrip("/") + "/"
    out = sys.argv[3] if len(sys.argv) > 3 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "runs", "game_files")
    n = 0
    for name, md5, size in files(package(game)):
        if not name.lower().startswith(prefix):
            continue
        p = os.path.join(out, *name.split("/"))
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with gzip.open(f"{DATA}/pool/{md5[:2]}/{md5[2:]}.gz") as fh, open(p, "wb") as o:
            o.write(fh.read())
        n += 1
    print(f"{n} files under {prefix} -> {os.path.abspath(out)}")


if __name__ == "__main__":
    main()

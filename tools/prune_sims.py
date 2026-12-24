"""Keep the practice games in memory (runs/sim) within a size, the oldest going first. Run by the batch scripts before each
batch: pruned by hand they filled the owner's disk twice (105 GB, and 45 GB with 8 GB left free on 2026-12-24: "it should be
250 gb"). Only a folder holding a game (g00) goes; never a link, a folder named in `KEEP`, or anything outside runs/sim,
so no real game is in reach.

  python -I tools/prune_sims.py [--gb 5]
"""
import argparse
import os
import re
import shutil

SIM = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "runs", "sim")
KEEP = {"gate", "issues", "barb_det_root"}
LINK = 0x400


def size(path):
    """the bytes under a folder, links not followed"""
    return sum(os.lstat(os.path.join(d, f)).st_size for d, _, fs in os.walk(path) for f in fs)


def is_link(path):
    """a symlink or a Windows junction: what is behind it is not ours to delete"""
    return os.path.islink(path) or bool(getattr(os.lstat(path), "st_file_attributes", 0) & LINK)


def over(root, limit, keep=KEEP):
    """the practice games to delete, oldest first, so the rest fit in `limit` bytes"""
    games = []
    for e in os.scandir(root):
        if e.name in keep or is_link(e.path) or not e.is_dir():
            continue
        subs = [x for x in os.scandir(e.path)]
        if any(re.fullmatch(r"g\d\d", x.name) for x in subs) and not any(is_link(x.path) for x in subs):
            games.append((e.stat().st_mtime, e.path, size(e.path)))
    total, out = sum(g[2] for g in games), []
    for _, path, n in sorted(games):
        if total <= limit:
            break
        out.append(path)
        total -= n
    return out


def main():
    """delete what is over the limit and say how much is free"""
    ap = argparse.ArgumentParser()
    ap.add_argument("--gb", type=float, default=5.0)
    a = ap.parse_args()
    gone = over(SIM, a.gb * 1e9) if os.path.isdir(SIM) else []
    for p in gone:
        shutil.rmtree(p, ignore_errors=True)
    print(f"practice games deleted: {len(gone)}, free {shutil.disk_usage(SIM).free / 1e9:.0f} GB")


if __name__ == "__main__":
    main()

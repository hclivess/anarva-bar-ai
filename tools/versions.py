"""Versions of Anarva side by side on the same starts, minute by minute, also while the games still run.

python -P -X utf8 tools/versions.py ha qk ql [--late] [--seeds 1,3,4,5] [--at 8,12,18,24]
python -P -X utf8 tools/versions.py v1a269 v1a270          real games, each by its own name

For each start and minute: our side's army against theirs, what the one of ours who makes the most makes a second (Liduric's beside it), the poorest
of our players' income, the metal our side has lying in store, what each side has lost, and the roles of our players one after another. Practice games
`runs/sim/es_<version>_<seed>` (20 minutes), with --late `el_...` (38 minutes). It gives no verdict: a game not at its end is marked
`runs`, and versions are judged by `score.py` once all have ended.
"""
import argparse, glob, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from vs_grower import HIS, read  # noqa: E402

STORE = re.compile(r"\[HARNESS\] stats f=(\d+) .*?team=(\d+) .*? m=(-?\d+)/.*? lost_m=(\d+)")


def stored(run):
    """{(team, minute): (metal in store, metal lost so far)} of a run"""
    out = {}
    with open(os.path.join(run, "g00", "infolog.txt"), encoding="utf8", errors="replace") as f:
        for line in f:
            if "[HARNESS] stats" in line and (m := STORE.search(line)):
                out[int(m[2]), round(int(m[1]) / 1800)] = (int(m[3]), int(m[4]))
    return out


def row(stats, roles, store, m, half):
    """(our army, theirs, the grower's income, the poorest's, metal in our stores, lost by us, by them) at minute `m`, or None where the game isn't there.
    A player with no line at that minute has fallen: it counts as nothing"""
    at = {t: stats[t, m] for t in range(2 * half) if (t, m) in stats}
    if not at:
        return None
    grower = max(range(half), key=lambda t: at.get(t, (0, 0, 0))[1])  # who makes the most: parts change hands (v1a272)
    ours = [at.get(t, (0, 0, 0)) for t in range(half)]
    return (sum(a[0] for a in ours), sum(at.get(t, (0, 0, 0))[0] for t in range(half, 2 * half)), ours[grower][1],
            min(a[1] for a in ours), sum(store.get((t, m), (0, 0))[0] for t in range(half)),
            *(sum(max((v[1] for (o, n), v in store.items() if o == t and n <= m), default=0) for t in side) for side in (range(half), range(half, 2 * half))))


def spans(roles, last):
    """Each player's roles one after another, `T0 grows 0:10-1:53, arms 1:53-3:31`, the last up to minute `last`"""
    by = {}
    for m, t, w in roles:
        by.setdefault(t, []).append((m, w))
    clock = lambda m: f"{int(m)}:{int(round(m * 60)) % 60:02d}"  # noqa: E731
    return "; ".join(f"T{t} " + ", ".join(f"{w} {clock(m)}-{clock(n)}" for (m, w), (n, _) in zip(r, r[1:] + [(last, "")])) for t, r in sorted(by.items()))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("versions", nargs="+")
    p.add_argument("--late", action="store_true")
    p.add_argument("--seeds", default="1,3,4,5")
    p.add_argument("--at", default="")
    a = p.parse_args()
    end = 38 if a.late else 20
    real_at = list(range(4, 60, 4)) if any(os.path.isdir(os.path.join("runs", v)) for v in a.versions) else None
    at = [int(x) for x in a.at.split(",")] if a.at else real_at or ([8, 12, 18, 24, 30, 36] if a.late else [8, 12, 16, 20])
    print("start min version | army ours v theirs | grower m/s (Liduric) | poorest m/s | in store | lost ours v theirs")
    real = [v for v in a.versions if os.path.isdir(os.path.join("runs", v))]
    for seed in ["real"] if real else a.seeds.split(","):
        games = {}
        for v in a.versions:
            run = os.path.join("runs", v) if real else f"runs/sim/{'el' if a.late else 'es'}_{v}_{seed}"
            if glob.glob(run + "/g00/infolog.txt"):
                games[v] = (*read(run), stored(run))
        for m in at:
            for v, (stats, roles, store) in games.items():
                half = (max(t for t, _ in stats) + 1) // 2 if stats else 0
                if half and (r := row(stats, roles, store, m, half)):
                    print(f"{seed:>5} {m:3} {v:>7} | {r[0]:7.0f} v {r[1]:<7.0f} | {r[2]:5.0f} ({HIS[m][0] if m in HIS else '-'}) | {r[3]:4.0f} | {r[4]:8} | {r[5]:6} v {r[6]}")
        for v, (stats, roles, _) in games.items():
            last = max((m for _, m in stats), default=0)
            print(f"{seed:>5}     {v:>7} : " + ("" if real else "ended" if last >= end else f"runs, at {last} min") + f" | {spans(roles, last)}")


if __name__ == "__main__":
    main()

"""How weapons really land: damage landed per shot fired against the def's damage, from the deep capture.

For each attacker, weapon and second: the shots it fired (d_shot), the damage it landed (d_dmg), the distance to the unit it
hit most and that unit's speed (d_pos, sampled each second). Summed per weapon and split by the target's speed and by the
distance as a share of the weapon's range, it shows what decides a hit: a slow projectile against a moving target (dodged),
a beam's delivery, the range.

    python tools/shots.py [replay ...]  [--weapon NAME] [--victim DEF]
    python tools/shots.py --sim runs/sim/<name> [...]

With --sim, the world model's landing set against the real one, gun by gun: every shot fired in the deep capture against
all it landed (no second left out for landing nothing), beside the sim's `shot` truth lines (dealt over the def's damage
x salvo). A gun the capture counts one shot per hit or fewer (`hits/shot` up to the blast's extra bodies) reads true;
a rapid-fire gun's shots are counted fewer than it fires (a Blitz: 5.95 hits a counted shot): it is set against the
engine's firing range instead (`--range`, the mean of its bouts).

With no replay, every replay in the deep capture. The share is the AI's `[ANV-LAND] share=` measured offline across the
library, against the def's default damage (an armour with its own damage reads off by that ratio).
"""
import argparse
import math
import os
import re
import sqlite3
import sys
from collections import defaultdict

sys.path.insert(0, __file__.rsplit("\\", 1)[0].rsplit("/", 1)[0])
from replaylib import DEEP  # noqa: E402


def range_shares(path):
    """Per attacker kind: the mean share of its bouts in an engine firing range (`firing_range.py`), every target, still
    and running, near and far"""
    out = defaultdict(list)
    if not path or not os.path.exists(path):
        return {}
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            m = re.search(r"\[RANGE\] att=(\S+) .* share=([\d.]+)", line)
            if m:
                out[m.group(1)].append(float(m.group(2)))
    return {k: sum(v) / len(v) for k, v in out.items()}


def sim_vs_real(db, runs, rng):
    """Per gun of a unit kind: the real share over the whole capture, the engine range's, and the sim's over the runs'
    truth lines"""
    sh, ld, ht = defaultdict(int), defaultdict(float), defaultdict(float)
    for (rid,) in db.execute("SELECT DISTINCT replay_id FROM d_shot").fetchall():
        for w, n in db.execute("SELECT weapon, COUNT(*) FROM d_shot WHERE replay_id=? AND f>=150 GROUP BY weapon", (rid,)):
            sh[w] += n
        for w, l, h in db.execute("SELECT weapon, SUM(dmg), SUM(hits) FROM d_dmg WHERE replay_id=? AND para=0 GROUP BY weapon",
                                  (rid,)):
            ld[w] += l or 0.0
            ht[w] += h or 0.0
    dmg = {r[0]: r[1] for r in db.execute("SELECT weapon, damage FROM weapondefs")}
    real = {}
    for w, n in sh.items():
        if n >= 200 and dmg.get(w):
            kind = w.split("_", 1)[0]
            # the most-fired gun of a kind stands for it, as the sim's line names the kind
            if kind not in real or n > real[kind][2]:
                real[kind] = (ld[w] / (n * dmg[w]), ht[w] / n, n, w)
    sim = defaultdict(lambda: [0.0, 0.0, 0])
    for r in runs:
        for path in sorted(__import__("glob").glob(f"{r}/g00/truth.txt")):
            with open(path, encoding="utf-8", errors="replace") as fh:
                for line in fh:
                    if line.startswith("shot "):
                        p = line.split()
                        e = sim[p[4]]
                        e[0] += float(p[8])
                        e[1] += float(p[7])
                        e[2] += 1
    print(f"{'kind':10s} {'real':>6s} {'range':>6s} {'sim':>6s} {'sim/real':>8s}  real shots, hits/shot, gun")
    rows = []
    for k in set(real) | set(rng):
        share, hps, n, w = real.get(k, (0.0, 99.0, 0, "-"))
        e = sim.get(k)
        if not e or e[2] < 50 or not e[1]:
            continue
        s = e[0] / e[1]
        fast = hps > 3.0  # a counted shot with more hits than any blast gives: the capture counts it fewer than it fires
        rows.append((k, share, s, n, hps, w, fast))
    for k, share, s, n, hps, w, fast in sorted(rows, key=lambda x: x[0]):
        # the capture's where it counts every shot, else the range's
        yard = rng.get(k) if fast else share
        ratio = f"{s / yard:8.2f}" if yard else "-"
        r = f"{rng[k]:6.3f}" if k in rng else "-"
        print(f"{k:10s} {'-' if fast else f'{share:6.3f}':>6s} {r:>6s} {s:6.3f} {ratio:>8s}  {n} {hps:.2f} {w}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("replays", nargs="*")
    ap.add_argument("--weapon")
    ap.add_argument("--victim")
    ap.add_argument("--sim", nargs="+", help="sim runs (runs/sim/<name>) to set against the capture")
    ap.add_argument("--range", default="runs/range0/infolog.txt", help="a firing range's infolog (`firing_range.py`)")
    a = ap.parse_args()
    db = sqlite3.connect(DEEP)
    db.row_factory = sqlite3.Row
    if a.sim:
        db.row_factory = None
        sim_vs_real(db, a.sim, range_shares(a.range))
        return
    wd = {r["weapon"]: dict(r) for r in db.execute("SELECT * FROM weapondefs")}
    ids = a.replays or [r[0] for r in db.execute("SELECT DISTINCT replay_id FROM d_shot")]
    # per weapon: bins of (speed bin, distance bin) -> [landed, def damage of the shots fired]
    agg = defaultdict(lambda: defaultdict(lambda: [0.0, 0.0, 0]))
    vict = defaultdict(lambda: defaultdict(lambda: [0.0, 0.0, 0]))
    for rid in ids:
        unit_def = {r["u"]: r["def"] for r in db.execute("SELECT u, def FROM d_unit WHERE replay_id=?", (rid,))}
        fired = defaultdict(int)
        for r in db.execute("SELECT f/30 s, u, weapon, COUNT(*) n FROM d_shot WHERE replay_id=? AND f>=150 GROUP BY s, u, weapon",
                            (rid,)):
            fired[(r["s"], r["u"], r["weapon"])] = r["n"]
        landed = defaultdict(lambda: [0.0, None, 0.0])
        for r in db.execute("SELECT sec, att_u, vic_u, weapon, SUM(dmg) d FROM d_dmg WHERE replay_id=? AND para=0 "
                            "GROUP BY sec, att_u, vic_u, weapon", (rid,)):
            k = (r["sec"], r["att_u"], r["weapon"])
            l = landed[k]
            l[0] += r["d"] or 0.0
            if r["vic_u"] is not None and (r["d"] or 0.0) > l[2]:
                l[1], l[2] = r["vic_u"], r["d"]
        need = {(k[0], k[1]) for k in fired} | {(k[0], v[1]) for k, v in landed.items() if v[1] is not None}
        pos = {}
        for r in db.execute("SELECT f/30 s, u, x, z, vx, vz FROM d_pos WHERE replay_id=? AND f%30=0", (rid,)):
            if (r["s"], r["u"]) in need:
                pos[(r["s"], r["u"])] = (r["x"], r["z"], r["vx"] or 0.0, r["vz"] or 0.0)
        for k, n in fired.items():
            w = wd.get(k[2])
            if not w or w["wtype"] == "DGun" or not w["damage"] or w["damage"] >= 99999 or a.weapon and a.weapon not in k[2]:
                continue
            l = landed.get(k)
            if not l or l[1] is None:
                continue  # fired at nothing we can place (a feature, the ground) or missed everything: no victim to bin by
            vdef = unit_def.get(l[1], "?")
            if a.victim and a.victim != vdef:
                continue
            p, q = pos.get((k[0], k[1])), pos.get((k[0], l[1]))
            if not p or not q:
                continue
            dist = math.hypot(p[0] - q[0], p[1] - q[1])
            spd = math.hypot(q[2], q[3]) * 30.0  # d_pos velocity is elmos a frame
            sb = min(int(spd // 20) * 20, 100)
            db_ = min(int(dist / max(w["range"], 1.0) * 4), 4)
            e = agg[k[2]][(sb, db_)]
            e[0] += l[0]
            e[1] += n * w["damage"]
            e[2] += 1
            v = vict[k[2]][vdef]
            v[0] += l[0]
            v[1] += n * w["damage"]
            v[2] += 1
    for wname in sorted(agg, key=lambda x: -sum(e[1] for e in agg[x].values())):
        tot = [sum(e[i] for e in agg[wname].values()) for i in range(3)]
        if tot[2] < 20:
            continue
        w = wd[wname]
        print(f"{wname} ({w['wtype']}, {w['damage']:.0f} dmg, {w['velocity']:.0f} el/s, range {w['range']:.0f}): "
              f"share {tot[0] / max(tot[1], 1):.2f} over {tot[2]} shooter-seconds")
        print("   target speed el/s ->  " + "  ".join(f"{s:>4}" for s in range(0, 101, 20)))
        for dbin in range(5):
            row = []
            for s in range(0, 101, 20):
                e = agg[wname].get((s, dbin))
                row.append(f"{e[0] / e[1]:4.2f}" if e and e[2] >= 5 and e[1] else "   -")
            print(f"   range {dbin * 25:>3}-{dbin * 25 + 25:<3}%       " + "  ".join(row))
        top = sorted(vict[wname].items(), key=lambda x: -x[1][1])[:6]
        print("   by target: " + ", ".join(f"{d} {e[0] / max(e[1], 1):.2f}({e[2]})" for d, e in top))


if __name__ == "__main__":
    main()

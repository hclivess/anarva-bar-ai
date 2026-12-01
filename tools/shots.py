"""How weapons really land: damage landed per shot fired against the def's damage, from the deep capture.

For each attacker, weapon and second: the shots it fired (d_shot), the damage it landed (d_dmg), the distance to the unit it
hit most and that unit's speed (d_pos, sampled each second). Summed per weapon and split by the target's speed and by the
distance as a share of the weapon's range, it shows what decides a hit: a slow projectile against a moving target (dodged),
a beam's delivery, the range.

    python tools/shots.py [replay ...]  [--weapon NAME] [--victim DEF]

With no replay, every replay in the deep capture. The share is the AI's `[ANV-LAND] share=` measured offline across the
library, against the def's default damage (an armour with its own damage reads off by that ratio).
"""
import argparse
import math
import sqlite3
import sys
from collections import defaultdict

sys.path.insert(0, __file__.rsplit("\\", 1)[0].rsplit("/", 1)[0])
from replaylib import DEEP  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("replays", nargs="*")
    ap.add_argument("--weapon")
    ap.add_argument("--victim")
    a = ap.parse_args()
    db = sqlite3.connect(DEEP)
    db.row_factory = sqlite3.Row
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

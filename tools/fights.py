"""Every fight of a game, both sides measured alike: python -P -X utf8 tools/fights.py <run> [<run> ...]

A fight is a chain of deaths of armed units, each within 1,000 and 20 s of another. For each side of it: the metal that was ever
within 1,200 of a death (came), how much of that stood there at once (together), what had a foe in its own range (firing), its
health on arrival, the mean range by metal, what it lost and to what. Then the fights by the odds at which they were fought, for
both sides: a side that trades worse than the other at the same odds fights worse, one that is mostly at bad odds picks worse."""
import bisect, collections, json, os, sqlite3, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import watch

NEAR, GAP, SEEN = 1000.0, 600, 1200.0


def defs():
    """What each kind costs, reaches and is: (metal, range, flies, stands still, armed, builder, tier)"""
    c = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
    q = "select name,cost_m,range,air,static,armed,builder,tl from unitdefs"
    return {r[0]: (float(r[1] or 0), float(r[2] or 0), bool(r[3]), bool(r[4]), bool(r[5]), bool(r[6]), r[7]) for r in c.execute(q)}


def chains(ds):
    """The deaths in chains: each death joins those within NEAR and GAP of it"""
    up = list(range(len(ds)))

    def top(i):
        """The chain's first"""
        while up[i] != i:
            up[i] = up[up[i]]
            i = up[i]
        return i
    lo = 0
    for i, d in enumerate(ds):
        while ds[lo][0] < d[0] - GAP:
            lo += 1
        for j in range(lo, i):
            if (ds[j][5] - d[5]) ** 2 + (ds[j][6] - d[6]) ** 2 <= NEAR ** 2:
                up[top(j)] = top(i)
    out = collections.defaultdict(list)
    for i, d in enumerate(ds):
        out[top(i)].append(d)
    return sorted(out.values(), key=lambda c: c[0][0])


def measure(run, D):
    """Each fight of `run` as a dict, sides `us` and `them`"""
    got = watch.track(run)
    if not got:
        return []
    units, deaths = got[0], got[1]
    fighter = lambda n: n in D and D[n][4] and not D[n][3] and not D[n][5]
    F = [(i, bool(v[0]), v[2], v[3]) for i, v in units.items() if fighter(v[2]) and v[3]]
    dead = {d[1]: d[0] for d in deaths}
    ds = sorted((d for d in deaths if fighter(d[4])), key=lambda d: d[0])
    fr = [[r[0] for r in u[3]] for u in F]
    out = []
    for ch in chains(ds):
        a, b = ch[0][0] - 300, ch[-1][0]
        px = np.array([d[5] for d in ch], float); pz = np.array([d[6] for d in ch], float)
        ts = list(range(a, b + 1, 150))
        came = {True: {}, False: {}}
        there = {True: [], False: []}; fire = {True: [], False: []}
        for t in ts:
            now = {True: [], False: []}
            for k, (i, o, n, tr) in enumerate(F):
                j = bisect.bisect_right(fr[k], t) - 1
                if j < 0 or t - fr[k][j] > 300 or dead.get(i, 1 << 30) <= t:
                    continue
                r = tr[j]
                if r[1] < px.min() - SEEN or r[1] > px.max() + SEEN or r[2] < pz.min() - SEEN or r[2] > pz.max() + SEEN:
                    continue
                if ((px - r[1]) ** 2 + (pz - r[2]) ** 2).min() > SEEN ** 2:
                    continue
                now[o].append((r[1], r[2], D[n][0], D[n][1]))
                came[o].setdefault(i, (n, r[3]))
            P = {o: np.array(now[o], float).reshape(-1, 4) for o in now}
            for o in (True, False):
                there[o].append(P[o][:, 2].sum())
                if len(P[o]) and len(P[not o]):
                    q = P[not o]
                    d2 = (P[o][:, None, 0] - q[None, :, 0]) ** 2 + (P[o][:, None, 1] - q[None, :, 1]) ** 2
                    fire[o].append(P[o][(d2 <= (P[o][:, 3] ** 2)[:, None]).any(1), 2].sum())
                else:
                    fire[o].append(0.0)
        f = {"run": run, "min": round(ch[0][0] / 1800, 1), "secs": (b - ch[0][0]) // 30, "x": float(px.mean()), "z": float(pz.mean())}
        both = [k for k in range(len(ts)) if there[True][k] > 0 and there[False][k] > 0]
        for o, s in ((True, "us"), (False, "them")):
            m = {i: D[n][0] for i, (n, _) in came[o].items()}
            tot = sum(m.values())
            mean = lambda v: float(np.mean([v[k] for k in both])) if both else 0.0
            f[s] = {
                "came": tot, "n": len(m), "together": mean(there[o]), "firing": mean(fire[o]),
                "lost": sum(D[d[4]][0] for d in ch if bool(d[2]) == o),
                "hp": sum(D[n][0] * h for n, h in came[o].values()) / tot if tot else 0.0,
                "range": sum(D[n][0] * D[n][1] for n, _ in came[o].values()) / tot if tot else 0.0,
                "cost": tot / len(m) if m else 0.0,
                "air": sum(D[n][0] for n, _ in came[o].values() if D[n][2]) / tot if tot else 0.0,
            }
            by = collections.Counter()
            for d in ch:
                if bool(d[2]) == o:
                    k = D.get(d[9])
                    by["nobody named" if not k else "aircraft" if k[2] else "towers" if k[3] else "ground units"] += D[d[4]][0]
            f[s]["by"] = dict(by)
        out.append(f)
    return out


BINS = [(0, .25), (.25, .5), (.5, .8), (.8, 1.25), (1.25, 2), (2, 4), (4, 1e9)]


def table(fs):
    """The fights by the odds each side fought them at, by the metal there at once, and what tells the sides apart"""
    print(f"{len(fs)} fights; lost: ours {sum(f['us']['lost'] for f in fs):,.0f}, theirs {sum(f['them']['lost'] for f in fs):,.0f}")
    print("odds (own metal there / foe's)   ours: fights  lost  killed  killed a metal lost | theirs: the same at the same odds")
    for lo, hi in BINS:
        row = []
        for s, e in (("us", "them"), ("them", "us")):
            g = [f for f in fs if f[e]["together"] > 0 and f[s]["together"] > 0 and lo <= f[s]["together"] / f[e]["together"] < hi]
            l, k = sum(f[s]["lost"] for f in g), sum(f[e]["lost"] for f in g)
            row.append(f"{len(g):4} {l:9,.0f} {k:9,.0f} {k / l if l else float('nan'):6.2f}")
        print(f"  {lo:>4}-{hi if hi < 1e9 else 'up':<5} " + " | ".join(row))
    for s in ("us", "them"):
        w = sum(f[s]["came"] for f in fs) or 1
        t = lambda k: sum(f[s][k] for f in fs)
        a = lambda k: sum(f[s][k] * f[s]["came"] for f in fs) / w
        by = collections.Counter()
        for f in fs:
            by.update(f[s]["by"])
        n = sum(by.values()) or 1
        print(f"{s:5} there at once {100 * t('together') / w:.0f}% of what came, firing {100 * t('firing') / (t('together') or 1):.0f}% of what was there, "
              f"health {a('hp'):.0f}%, range {a('range'):.0f}, cost a unit {a('cost'):.0f}, aircraft {100 * a('air'):.0f}%, killed by "
              + ", ".join(f"{k} {100 * v / n:.0f}%" for k, v in by.most_common()))


if __name__ == "__main__":
    D, every = defs(), []
    for r in sys.argv[1:]:
        fs = measure(r, D)
        every += fs
        print(f"== {r}"); table(fs)
    if len(sys.argv) > 2:
        print("== all"); table(every)
    os.makedirs("runs/sim", exist_ok=True)
    json.dump(every, open("runs/sim/fights.json", "w"))

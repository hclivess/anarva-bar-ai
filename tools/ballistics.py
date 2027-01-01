"""The ballistics of a game: what each gun's shell does on its way, how much of its fire really lands, and whom it pays to aim at.

    python -P -X utf8 tools/ballistics.py <run> [<run> ...] [--side ours|theirs] [--tall 20]

1. FLIGHT. For each shell gun used (a `Cannon`; the engine's low arc and the high one, from muzzle speed and the map's gravity, level
   ground): seconds in the air at 50 and 100 % of its reach, the angle it comes down at, how far a walker of 45 a second goes
   meanwhile, and `behind`: how far past a target `--tall` high the shell still passes low enough to hit a body of that height. A flat
   arc that goes long hits the next in the column; a steep one hits the ground there.
2. LANDED. Damage landed in the 4 s after each look (2 s apart) at which the gun has its target in reach, on anyone, over what its
   weapon deals in 4 s: by the target's speed, by distance as a share of the reach, and how much fell on others than the target.
3. WHOM TO AIM AT. The same for a target that walks with two or more of its side (within 300, the same way): by its place in that
   group along its walk (front, middle, rear third) and by its place from the gun; each kind of gun compared with itself
   (Mantel-Haenszel style weights), a 90 % range from drawing whole minutes of games again (200 draws).

Targets: theirs by the attack order carried (harness, each 2 s), ours by the last `[ANV-AIM]`, at most 10 s old. Hits: the tapes'
damage events (E 9 ours hit, E 17 theirs hit), each with its shooter. NOT covered: shots fired (the engine tells a shot only under an attack
order), so a gun that did not fire reads as one that missed; slopes and cliffs in the flight table; weapons other than a unit's
strongest."""
import sys, collections, math, sqlite3, bisect, re, random, argparse, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def arcs(v, g, x, h=0.0):
    """((seconds, degrees down) low, the same high) of a shell of speed `v` under gravity `g` at ground distance `x`, `h` higher; None out of reach."""
    disc = v ** 4 - g * (g * x * x + 2 * h * v * v)
    if disc < 0 or x <= 0:
        return None
    out = []
    for s in (-1, 1):
        a = math.atan((v * v + s * math.sqrt(disc)) / (g * x))
        t = x / (v * math.cos(a))
        out.append((t, math.degrees(math.atan2(g * t - v * math.sin(a), v * math.cos(a)))))
    return tuple(out)


def behind(deg, tall):
    """How far past a target's top the shell still flies lower than `tall`."""
    return tall / math.tan(math.radians(deg)) if deg > 0 else float("inf")


def third(q, names):
    return names[0] if q < 1 / 3 else names[1] if q < 2 / 3 else names[2]


def ratio(rows, a, b):
    """Landed at `a` over landed at `b`, each kind of gun against itself. rows: (kind, place, landed)."""
    k = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0.0]))
    for kind, place, got in rows:
        c = k[kind][place]
        c[0] += 1
        c[1] += got
    num = den = 0.0
    for z in k.values():
        (n, x), (m, y) = z[a], z[b]
        if n and m:
            num += x * m / (n + m)
            den += y * n / (n + m)
    return num / den if den else float("nan")


def main():
    import watch
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--side", default="")
    ap.add_argument("--tall", type=float, default=20.0)
    a = ap.parse_args()
    db = sqlite3.connect(f"file:{ROOT}/runs/replays_deep.db?mode=ro", uri=True)
    ud = {r[0]: r[1:] for r in db.execute("select name,cost_m,speed,air from unitdefs")}
    grav = {n: g for n, g in db.execute("select name,max(gravity) from d_map group by name")}
    gun = {}
    for u, rg, rl, dm, ao, ve, ty in db.execute("select unit,range,reload,damage,aoe,velocity,wtype from weapondefs"):
        x = (dm / max(rl, 0.03), rg, ao, ve, ty)
        gun[u] = max(gun.get(u, x), x)
    shell = lambda k: k in gun and k in ud and not ud[k][2] and not k.endswith("com") and gun[k][3] > 0 and gun[k][4] in ("Cannon", "MissileLauncher", "LaserCannon")
    L = collections.defaultdict(lambda: [0, 0.0, 0.0])
    place = {"walk": [], "gun": []}
    used = collections.Counter()
    gr = None
    for run in a.runs:
        base = f"{ROOT}/runs/{run}/g00"
        m = re.search(r"mapname=([^;]+)", open(f"{base}/script.txt", encoding="utf8", errors="replace").read(), re.I)
        if m and m[1].strip() in grav:
            gr = grav[m[1].strip()]
        U, _D, _last, _h = watch.track(run)
        aim = collections.defaultdict(list)
        for l in open(f"{base}/infolog.txt", encoding="utf8", errors="replace"):
            m = re.search(r"\[ANV-AIM\] f=(\d+) u=(\d+) \S+ #(\d+)", l)
            if m:
                aim[int(m[2])].append((int(m[1]), int(m[3])))
        hit = collections.defaultdict(list)
        for t in range(4):
            if not os.path.exists(f"{base}/tape_{t}.txt"):
                continue
            f = 0
            for l in open(f"{base}/tape_{t}.txt", encoding="utf8", errors="replace"):
                if l[:4] == "E 3 ":
                    f = int(l.split()[2])
                elif l[:4] == "E 9 " or l[:5] == "E 17 ":
                    q = l.split()
                    v, s = int(q[2]), int(q[3])
                    # our own hits are told to the shooter's player, the hits we take to the victim's: each once
                    if s in U and v in U and U[s][0] != U[v][0] and U[s if q[1] == "17" else v][1] == t:
                        hit[s].append((f, v, float(q[4])))
        snap = collections.defaultdict(lambda: ({}, {}))
        for u, v in U.items():
            if v[2] not in ud or ud[v[2]][2]:
                continue
            for p, n in zip(v[3], v[3][1:]):
                dt = (n[0] - p[0]) / 30
                if 0 < dt <= 4:
                    snap[p[0] // 60][0 if v[0] else 1][u] = (p[1], p[2], (n[1] - p[1]) / dt, (n[2] - p[2]) / dt)
        for u, v in U.items():
            s = 0 if v[0] else 1
            if not shell(v[2]) or a.side and a.side != ("ours", "theirs")[s]:
                continue
            dps, reach, _ao, ve, _ty = gun[v[2]]
            hs = hit.get(u, [])
            hf = [x[0] for x in hs]
            for p in v[3]:
                if s:
                    T = str(p[5])
                    T = int(T[1:]) if T[:1] == "#" and T[1:].isdigit() else None
                else:
                    j = bisect.bisect_right(aim[u], (p[0], 1 << 40)) - 1
                    T = aim[u][j][1] if j >= 0 and p[0] - aim[u][j][0] <= 300 else None
                G = snap[p[0] // 60][1 - s]
                if T not in G:
                    continue
                x = G[T]
                di = math.dist(x[:2], (p[1], p[2]))
                if di > reach:
                    continue
                i, j = bisect.bisect_left(hf, p[0]), bisect.bisect_left(hf, p[0] + 120)
                got = sum(z[2] for z in hs[i:j]) / (dps * 4)
                oth = sum(z[2] for z in hs[i:j] if z[1] != T) / (dps * 4)
                sp = math.hypot(x[2], x[3])
                used[v[2]] += 1
                who = ("ours", "theirs")[s]
                for key in ((who, "all"), (who, "target stands" if sp < 10 else "walks under 50" if sp < 50 else "walks 50+"), (who, f"at {('0-50', '50-80', '80-100')[(di > reach * .5) + (di > reach * .8)]} % of reach"), (who, "kind " + v[2])):
                    r = L[key]
                    r[0] += 1
                    r[1] += got
                    r[2] += oth
                if sp < 20:
                    continue
                C = [y for w, y in G.items() if w != T and math.dist(y[:2], x[:2]) < 300 and y[2] * x[2] + y[3] * x[3] > 0.5 * sp * max(math.hypot(y[2], y[3]), 1)]
                if len(C) < 2:
                    continue
                al = x[0] * x[2] + x[1] * x[3]
                fr = sum(y[0] * x[2] + y[1] * x[3] > al for y in C) / len(C)
                ne = sum(math.dist(y[:2], (p[1], p[2])) < di for y in C) / len(C)
                block = (run, p[0] // 1800)
                place["walk"].append((block, v[2], third(fr, ("front", "middle", "rear")), got))
                place["gun"].append((block, v[2], third(ne, ("nearest", "middle", "farthest")), got))
    g = gr or 130.0
    print(f"1. FLIGHT (gravity {g:.0f}{'' if gr else ', the map is not in the table: 130 taken'}; level ground; each cell low arc / high arc)")
    for k, n in used.most_common(40):
        _d, reach, ao, ve, ty = gun[k]
        if ty != "Cannon":
            continue
        cells = []
        for q in (0.5, 1.0):
            r = arcs(ve, g, reach * q)
            if r:
                cells.append(f"at {reach * q:4.0f}: {r[0][0]:.1f}/{r[1][0]:.1f} s, down {r[0][1]:2.0f}/{r[1][1]:2.0f} deg, walker goes {45 * r[0][0]:3.0f}/{45 * r[1][0]:3.0f}, behind {behind(r[0][1], a.tall):3.0f}/{behind(r[1][1], a.tall):3.0f}")
        print(f"  {k:12} blast {ao:3.0f} | " + " | ".join(cells))
    print("2. LANDED, of what the gun deals in that time (looks, landed, of it on others than the target)")
    for (who, what), (n, x, y) in sorted(L.items(), key=lambda t: (t[0][0], t[0][1].startswith("kind"), -t[1][0])):
        if n >= 60:
            print(f"  {who:6} {what:24} {n:6} {x / n:5.2f} {y / n:5.2f}")
    print("3. WHOM TO AIM AT in a walking group (each kind of gun against itself)")
    rnd = random.Random(1)
    for w, (f1, f2), names in (("walk", ("front", "rear"), ("front", "middle", "rear")), ("gun", ("nearest", "farthest"), ("nearest", "middle", "farthest"))):
        R = place[w]
        by = collections.defaultdict(list)
        for b, *r in R:
            by[b].append(r)
        keys = list(by)
        dr = sorted(x for x in (ratio([r for b in rnd.choices(keys, k=len(keys)) for r in by[b]], f1, f2) for _ in range(200)) if x == x) if keys else []
        print("  " + " | ".join(f"{z} {sum(r[2] == z for r in R)} looks {sum(r[3] for r in R if r[2] == z) / max(sum(r[2] == z for r in R), 1):.2f}" for z in names), f"|| {f1} over {f2}: {ratio([r[1:] for r in R], f1, f2):.2f}", f"(90 %: {dr[len(dr) // 20]:.2f}-{dr[-len(dr) // 20 - 1]:.2f})" if len(dr) > 20 else "(too few)")


if __name__ == "__main__":
    main()

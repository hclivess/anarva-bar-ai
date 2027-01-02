"""Every meeting of fighters: at what odds on the spot it began, who walked into it, and what both sides lost in it.

python -P -X utf8 tools/contacts.py <run>[,<run>] [from minute] [to minute]

A meeting begins when a mobile fighter of ours and one of theirs come within the longer of their two ranges where neither side had such a
pair within 900 in the last 20 s. Counted there, in metal: both sides' fighters within 900, and ours within 2,500 (who could have come).
Armed buildings within 900 are counted from their deaths and births in the same record only if the recorder gives them: it gives mobile
units alone, so a meeting beside towers reads too good for the side that attacks them. Losses: fighters fallen within 1,200 in 40 s."""
import bisect, collections, math, sqlite3, sys
sys.path.insert(0, 'tools')

ORDER = {0: 'no order', 10: 'walk', 16: 'fight', 20: 'attack', 25: 'guard', 15: 'patrol', 40: 'repair', 90: 'reclaim'}


def main():
    """Read the runs, find the meetings, and tell them by odds and by who walked"""
    import live, watch
    lo = float(sys.argv[2]) if len(sys.argv) > 2 else 2
    hi = float(sys.argv[3]) if len(sys.argv) > 3 else 21
    c = sqlite3.connect('file:runs/replays_deep.db?mode=ro', uri=True)
    D = {n: (m, r) for n, m, a, b, s, r in c.execute('select name,cost_m,armed,builder,speed,range from unitdefs') if a and not b and s and n[3:] != 'com'}
    R, M = [], []
    for run in sys.argv[1].split(','):
        units, dead, _, _ = watch.track(run)
        died = {i: f for f, i, *_ in dead}
        P = [(i, o, *D[k], [r[0] for r in rows], rows) for i, (o, t, k, rows) in units.items() if k in D and rows]
        falls = [(f, o, D[k][0], x, z) for f, i, o, t, k, x, z, *_ in dead if k in D]
        by = {i: (r[-1] or '-') for _, i, *r in dead}
        ids = [(f, i, x, z, D[k][0]) for f, i, o, t, k, x, z, *_ in dead if k in D and o]
        open_ = []  # meetings of the last 20 s: [last seen, x, z]

        def at(u, f):
            """Where `u` is at frame `f`: its last row by then, none before its first or after its death"""
            j = bisect.bisect_right(u[4], f) - 1
            return u[5][j][1:3] if j >= 0 and died.get(u[0], 9e9) >= f else None
        for f in range(int(lo * 1800), int(hi * 1800), 60):
            A = [(u, p) for u in P if (p := at(u, f))]
            ours, theirs = [a for a in A if a[0][1]], [a for a in A if not a[0][1]]
            grid = collections.defaultdict(list)
            for a in theirs:
                grid[int(a[1][0] // 900), int(a[1][1] // 900)].append(a)
            for u, p in ours:
                gx, gz = int(p[0] // 900), int(p[1] // 900)
                for e, q in (x for dx in (-1, 0, 1) for dz in (-1, 0, 1) for x in grid.get((gx + dx, gz + dz), ())):
                    if math.dist(p, q) > max(u[3], e[3]):
                        continue
                    old = next((m for m in open_ if f - m[0] <= 600 and math.dist(m[1:], p) < 900), None)
                    if old:
                        old[0] = f
                        break
                    open_.append([f, *p])
                    near = lambda S, r: sum(v[2] for v, w in S if math.dist(w, p) <= r)
                    p0, q0 = at(u, f - 120), at(e, f - 120)
                    a, b = math.dist(p0, p) if p0 else 0, math.dist(q0, q) if q0 else 0
                    lost = [sum(m for g, o, m, x, z in falls if o == s and f <= g < f + 1200 and math.dist((x, z), p) < 1200) for s in (True, False)]
                    R.append((near(ours, 900), near(theirs, 900), near(ours, 2500), near(theirs, 2500), a / max(a + b, 1), *lost))
                    # as it goes on, 4 to 24 s in: each side's metal there, and the share of it with a foe in its own range
                    G = []
                    for g in range(f + 120, f + 840, 120):
                        S = [[(v[2], v[3], w) for v in P if v[1] == s and (w := at(v, g)) and math.dist(w, p) <= 900] for s in (True, False)]
                        G.append([x for s in (0, 1) for x in (sum(m for m, _, _ in S[s]), sum(m for m, r, w in S[s] if any(math.dist(w, y) <= r + 20 for _, _, y in S[1 - s])))])
                    # what ours there without a foe in range do 8 s in: their order, and whether they come nearer to the foe in the next 4 s
                    B = collections.Counter()
                    F = [w for v in P if not v[1] and (w := at(v, f + 240)) and math.dist(w, p) <= 900]
                    for v in P:
                        if v[1] and F and (w := at(v, f + 240)) and math.dist(w, p) <= 900 and (n := min(math.dist(w, y) for y in F)) > v[3] + 20:
                            w2 = at(v, f + 360) or w
                            y = min(F, key=lambda y: math.dist(w, y))
                            go = math.dist(w, y) - math.dist(w2, y)
                            j = bisect.bisect_right(v[4], f + 240) - 1
                            B[ORDER.get(v[5][j][4], 'builds') + (', comes nearer' if go > 40 else ', goes away' if go < -40 else ', stays')] += v[2]
                    C = collections.Counter()
                    for g, i, x, z, m in ids:
                        if f <= g < f + 1200 and math.dist((x, z), p) < 1200:
                            C[by[i]] += m
                    M.append((R[-1], G, C, B))
                    break
    print(f'{sys.argv[1]} {lo:.0f}-{hi:.0f} min: {len(R)} meetings, ours lost {sum(r[5] for r in R):.0f}, theirs {sum(r[6] for r in R):.0f} metal of fighters')
    odds = lambda a, b: 0 if 2 * a <= b else 1 if a < b else 2 if a < 2 * b else 3
    names = ['1:2 or worse', 'below even', 'even to 2:1', '2:1 or better']
    for who, test in (('they came', lambda r: r[4] < .34), ('both', lambda r: .34 <= r[4] <= .66), ('we walked in', lambda r: r[4] > .66)):
        for k, n in enumerate(names):
            q = [r for r in R if test(r) and odds(r[0], r[1]) == k]
            if q:
                help_ = sum(1 for r in q if k < 2 and r[2] >= r[3]) / len(q)
                print(f'  {who:13}{n:14}{len(q):4} meetings  lost {sum(r[5] for r in q):6.0f} killed {sum(r[6] for r in q):6.0f}' + (f'  enough of ours within 2,500 in {help_:.0%}' if k < 2 else ''))

    for k, n in enumerate(names):
        q = [m for m in M if odds(m[0][0], m[0][1]) == k]
        if q:
            G = [[sum(m[1][j][i] for m in q) for i in range(4)] for j in range(6)]
            print(f'  {n}: ours v theirs there at 4, 8 .. 24 s ' + ' '.join(f'{g[0]:.0f}/{g[2]:.0f}' for g in G) + ' | with a foe in range ' + ' '.join(f'{g[1] / max(g[0], 1):.0%}/{g[3] / max(g[2], 1):.0%}' for g in G))
            B = sum((m[3] for m in q), collections.Counter())
            print('      ours with no foe in range 8 s in: ' + ', '.join(f'{a} {b / max(sum(B.values()), 1):.0%}' for a, b in B.most_common(9)))
            C = sum((m[2] for m in q), collections.Counter())
            print('      killed by ' + ', '.join(f'{live.hum(a.strip("~"))} {b:.0f}' for a, b in C.most_common(12)))


if __name__ == '__main__':
    main()

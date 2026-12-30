"""When their first fighter was foretold at the start against when it stood and when it first came within 900 of a building place of ours, by the recorded places; and what players
do: the first fighter of either side in the library's 1v1s. python -P -X utf8 first_fighter.py <run> [..]"""
import sys, re, math, sqlite3, statistics as S
sys.path.insert(0, 'tools')
import watch
d = sqlite3.connect('runs/replays_deep.db'); a = sqlite3.connect('runs/replays.db')
C = {n: (ar, b, fl) for n, ar, b, fl in d.execute('select name,armed,builder,air from unitdefs')}
fighter = lambda k: k in C and C[k][0] and not C[k][1]
for run in sys.argv[1:]:
    try: T = open(f'runs/{run}/g00/infolog.txt', encoding='utf8', errors='replace').read(); U = watch.track(run)[0]
    except Exception as e: print(run, 'no record', type(e).__name__); continue
    told = [int(x) for x in re.findall(r'their first fighter at (\d+) s', T)][:4]
    done, near = [], []
    home = [u[3][0][1:3] for u in U.values() if u[0] and u[2].endswith('com')]
    for u in U.values():
        if u[0] or not fighter(u[2]) or not u[3]: continue
        done.append(u[3][0][0] / 30)
        near += [p[0] / 30 for p in u[3] if any(math.dist(p[1:3], h) < 900 for h in home)][:1]
    m = re.search(r'map(?:name)?\s*=\s*([^;\r\n]+)', T, re.I)
    print(run, 'told', told, '| stood', [round(x) for x in sorted(done)[:3]], '| near our start', round(min(near)) if near else None)
v = []
for rid, in a.execute("select id from replays where format='1v1'").fetchall():
    x = {}
    for de, t, f in d.execute('select def,team,done_f from d_unit where replay_id=? and done_f>0 and born_f>0 order by done_f limit 120', (rid,)):
        if fighter(de) and t not in x and not d.execute('select static from unitdefs where name=?', (de,)).fetchone()[0]: x[t] = f / 30
    v += x.values()
v.sort(); print('players, 1v1:', len(v), 'soonest', [round(x) for x in v[:5]], 'quartiles', [round(x) for x in S.quantiles(v, n=4)])

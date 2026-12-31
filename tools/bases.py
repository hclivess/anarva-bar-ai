"""Our base beside the winners': what a player has standing at 10, 15 and 20 minutes, by group, in our 4v4 and with the
winners of recorded team games (3-5 a side, mixed maps; medians), and the groups furthest from theirs by plain metal, the
largest first. The largest gap is the next work.

Owner, 2026-12-31: "you keep watching real player games but you never take any notes really, your base composition has not
changed ever" / "good that you have a database of plays youve seen and did absolutely nothing about".

    python -P -X utf8 tools/bases.py runs/<run>"""
import collections
import os
import sqlite3
import statistics as S
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
U = {}


def grp(k):
    if k not in U or (U[k][2] and not U[k][3]): return None
    e=k[3:]
    if e in('mex','mext15'): return 'extractors'
    if e in('moho',): return 'adv extractors'
    if e=='solar': return 'Solars'
    if e=='advsol': return 'Adv Solars'
    if e in('win','tide'): return 'wind/tidal'
    if e in('fus','ckfus','afus','geo','ageo','uwfus'): return 'fusion/geo'
    if e in('makr','econv','mmkr','adveconv','fmkr'): return 'converters'
    if e.startswith('nanotc'): return 'constr. turrets'
    if e[-4:]=='stor' or 'store' in e: return 'storages'
    if U[k][3]: return 'plants'
    if U[k][4]: return 'towers'
    if 'rad' in e or 'jam' in e: return 'radar/jammer'


G=['extractors','adv extractors','Solars','Adv Solars','wind/tidal','fusion/geo','converters','constr. turrets','storages','plants','towers','radar/jammer']


def gaps(ours, theirs):
    """The groups by how far our metal in them is from the winners' (more than theirs: plus), the furthest first."""
    d = [(g, ours.get(g, 0) - theirs.get(g, 0)) for g in G]
    return sorted((x for x in d if x[1]), key=lambda x: -abs(x[1]))


def medians(R):
    """One base of many: the median of each group, count and metal."""
    return tuple({g: S.median(x[i].get(g, 0) for x in R) for g in G} for i in (0, 1))


def winners(c, w):
    """What the winners of recorded team games had standing, a player, by minute: a list of (counts, metal)."""
    T=collections.defaultdict(dict)
    for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
    R=collections.defaultdict(list)
    for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
        q=T.get(r)
        if not q: continue
        m=collections.Counter(a for a,_ in q.values())
        if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
        end=c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0
        N=sum(1 for v in q.values() if v[1]); units=[(t,k,a,b or 9e9) for t,k,a,b in c.execute('select team,def,done_f,died_f from d_unit where replay_id=? and done_f>0',(r,)) if t in q and q[t][1] and grp(k)]
        for mi in(10,15,20):
            f=mi*1800
            if end<f or not N: continue
            n=collections.Counter(); v=collections.Counter()
            for t,k,a,b in units:
                if a<=f<b: n[grp(k)]+=1/N; v[grp(k)]+=U[k][0]/N
            R[mi].append((n,v))
    return R


def ours(path):
    """What a player of ours had standing by minute, from the game's record of buildings (a 4v4: our teams are 0-3)."""
    cur, on, teams = {}, None, set()
    for l in open(path, encoding="utf8", errors="replace"):
        q = l.rstrip("\n").split("\t")
        if len(q) < 6:
            f = int(q[0]) if q[0].isdigit() else 0
            mi = round(f / 1800)
            on = None
            if mi in (10, 15, 20) and abs(f - mi * 1800) < 450:
                on = cur[mi] = (collections.Counter(), collections.Counter())
            continue
        teams.add(int(q[0]))
        if on is None or int(q[0]) > 3 or float(q[6]) < 100:
            continue
        k = q[1] if q[1] in U else q[2]
        g = grp(k)
        if g:
            on[0][g] += 0.25
            on[1][g] += U[k][0] / 4
    return cur, len(teams)


def main():
    run = sys.argv[1]
    path = os.path.join(ROOT, run, "g00/LuaUI/Config/live_units_hist.txt")
    if not os.path.exists(path):
        return print("no record of buildings in", run)
    c = sqlite3.connect(f"file:{ROOT}/runs/replays_deep.db?mode=ro", uri=True)
    w = sqlite3.connect(f"file:{ROOT}/runs/replays.db?mode=ro", uri=True)
    U.update({n: x for n, *x in c.execute("select name,cost_m,builder,speed,factory,armed from unitdefs")})
    us, teams = ours(path)
    if teams < 6:
        return print("not a team game: the recorded bases are of games of 3-5 a side")
    W = winners(c, w)
    for m in sorted(us):
        n, v = medians(W[m])
        print(f"{m} min, a player, standing: ours / winners' (median of {len(W[m])} games); base metal {sum(us[m][1].values()):.0f} / {S.median(sum(x[1].values()) for x in W[m]):.0f}")
        for g, d in gaps(us[m][1], v):
            print(f"  {g:16} {us[m][0].get(g, 0):5.1f} / {n[g]:5.1f}   {d:+7.0f} metal")


if __name__ == "__main__":
    main()

"""strategy.py: what the best players decided above single fights, and what they had seen before each decision (owner,
2026-12-21: "after you are done with tactics maybe you should start strategy"; the goal: "extract logic from numbers so no
static rules are added").

    python -I tools/strategy.py <replay id prefix> [--team T]      one game: each side's decisions, minute by minute
    python -I tools/strategy.py --best N                            the N best 1v1 winners' deep replays, decisions pooled

A decision is an event in the replay, never a guess at intent:
  - lab: a lab of a kind the side had not had begun (its tier and kind);
  - tier: the first fighter of a higher tier than any before;
  - forward (per minute, not an event): the share of the side's fighters' metal standing in the enemy's half (past the
    midpoint between the starts); an attack is this share rising, a pull-back it falling (the largest group flickered
    between near-equal groups second by second in 18a2046b, so no group is singled out);
  - expand: an extractor begun more than half the way to the enemy's start.
Beside each it prints what the side knew and had at that second, every value from the game itself:
  - own: metal income (the engine's), extractors, fighters' metal (hp-weighted: a hurt army counts for less);
  - seen: the enemy's fighters' metal in our sight at that second, the most of it seen in the 60 s before, and the
    highest enemy tier seen so far (the `los` mask on the enemy's positions, bit 1 = in our sight);
  - their true fighters' metal at that second (what the player could not know), to tell a read from a blind call.
The pooled view gives, per decision, the spread (quartiles) of: own army over the enemy army last seen, own income over
the enemy's, and the minute. These are the comparisons a player's choice followed; the AI is to make the same comparison
live, never take the quartile as a threshold (CLAUDE.md §2).
"""
import collections
import math
import sqlite3
import sys

SEEN_S = 60   # s: what was seen this long before a decision still counts as known (a scout's report a minute old)

db = sqlite3.connect("file:runs/replays_deep.db?mode=ro", uri=True)
rdb = sqlite3.connect("file:runs/replays.db?mode=ro", uri=True)
D = {r[0]: r for r in db.execute("select name,cost_m,hp,speed,range,armed,builder,static,air,factory,tl from unitdefs")}
fighter = lambda n: n in D and D[n][5] and not D[n][6] and not D[n][7]
lab = lambda n: n in D and D[n][9]  # labs are not static in unitdefs
mex = lambda n: n in D and "mex" in n
tier = lambda n: D[n][10] or 1 if n in D else 1


def game(rid):
    """Each side's decisions in one replay, each with what it had and had seen."""
    unit = {}
    for u, d, t, born, died, x, z in db.execute(
            "select u,def,team,born_f,died_f,x,z from d_unit where replay_id=?", (rid,)):
        unit[u] = (d, t, born or 0, died, x, z)
    starts = {t: (x, z) for t, x, z in db.execute("select team,x,z from d_start where replay_id=?", (rid,))}
    teams = sorted(starts)
    if len(teams) != 2:
        return None
    inc = collections.defaultdict(dict)
    for f, t, m in db.execute("select f,team,m_inc from d_res where replay_id=?", (rid,)):
        inc[t][f // 30] = m
    # the `los` mask: 2 bits per ally team, ally a at bit 2a (1 sight, 2 radar; zz_replay_analyzer.lua losMask). A
    # team's ally is the pair always set on its own units; the other side saw a unit when its own ally's sight bit is on.
    rows = db.execute("select f,u,x,z,hp,los from d_pos where replay_id=?", (rid,)).fetchall()
    pair = collections.defaultdict(collections.Counter)
    for f, u, x, z, hp, los in rows[:20000]:
        if u in unit:
            for a in range(4):
                if (los or 0) >> (2 * a) & 3 == 3:
                    pair[unit[u][1]][a] += 1
    ally = {t: c.most_common(1)[0][0] for t, c in pair.items()}
    pos = collections.defaultdict(dict)  # sec -> u -> (x, z, hp, seen by the other side's sight)
    for f, u, x, z, hp, los in rows:
        if u in unit and fighter(unit[u][0]):
            t = unit[u][1]
            o = [a for tt, a in ally.items() if tt != t]
            seen = bool(o) and bool((los or 0) >> (2 * o[0]) & 1)
            pos[f // 30][u] = (x, z, 1.0 if hp is None else hp, seen)
    secs = sorted(pos)
    a, b = starts[teams[0]], starts[teams[1]]
    ab = (b[0] - a[0], b[1] - a[1])
    L2 = max(ab[0] ** 2 + ab[1] ** 2, 1)
    along = lambda t, x, z: ((x - a[0]) * ab[0] + (z - a[1]) * ab[1]) / L2 if t == teams[0] else \
        1 - ((x - a[0]) * ab[0] + (z - a[1]) * ab[1]) / L2
    worth = lambda u, p: D[unit[u][0]][1] * p[2]
    events = []
    # what each side had and saw, each second
    state = {}
    seen_hist = {t: collections.deque() for t in teams}
    top_tier_seen = {t: 0 for t in teams}
    last_inc = {t: 0.0 for t in teams}
    for s in secs:
        h = pos[s]
        for t in teams:
            o = [x for x in teams if x != t][0]
            mine = [(u, p) for u, p in h.items() if unit[u][1] == t]
            theirs = [(u, p) for u, p in h.items() if unit[u][1] == o]
            seen_now = sum(worth(u, p) for u, p in theirs if p[3])
            for u, p in theirs:
                if p[3]:
                    top_tier_seen[t] = max(top_tier_seen[t], tier(unit[u][0]))
            q = seen_hist[t]
            q.append((s, seen_now))
            while q and q[0][0] < s - SEEN_S:
                q.popleft()
            last_inc[t] = inc[t].get(s, last_inc[t])
            state[(t, s)] = dict(
                own=sum(worth(u, p) for u, p in mine), seen=seen_now, seen60=max(v for _, v in q),
                truth=sum(worth(u, p) for u, p in theirs), inc=last_inc[t], tier_seen=top_tier_seen[t])
            # the share of the army's metal standing in their half: the attack read off the map, second by second
            far = sum(worth(u, p) for u, p in mine if along(t, p[0], p[1]) > 0.5)
            state[(t, s)]["forward"] = far / max(state[(t, s)]["own"], 1.0)
    # labs, tiers, expansions from the unit list
    had_labs = {t: set() for t in teams}
    top_tier = {t: 0 for t in teams}
    for u, (d, t, born, died, ux, uz) in sorted(unit.items(), key=lambda x: x[1][2]):
        if t not in teams or d not in D:
            continue
        s = born // 30
        if lab(d) and d not in had_labs[t]:
            had_labs[t].add(d)
            events.append((s, t, "lab", f"{d} (T{tier(d)})"))
        if fighter(d) and tier(d) > top_tier[t]:
            if top_tier[t]:
                events.append((s, t, "tier", f"T{tier(d)} {d}"))
            top_tier[t] = tier(d)
        if mex(d):
            if ux is not None and along(t, ux, uz) > 0.5:
                events.append((s, t, "expand", f"{d} at {along(t, ux, uz):.2f}"))
    events.sort()
    out = []
    for s, t, k, what in events:
        st = state.get((t, s)) or state.get((t, min(secs, key=lambda x: abs(x - s)) if secs else 0))
        o = [x for x in teams if x != t][0]
        so = state.get((o, s)) or {}
        if not st:
            continue
        out.append(dict(s=s, t=t, kind=k, what=what, **st, their_inc=so.get("inc", 0.0)))
    minutes = []
    for t in teams:
        for m in range(0, (secs[-1] if secs else 0) // 60 + 1):
            st = state.get((t, m * 60 + 59)) or state.get((t, m * 60))
            if st:
                o = [x for x in teams if x != t][0]
                so = state.get((o, m * 60 + 59)) or state.get((o, m * 60)) or {}
                minutes.append(dict(m=m, t=t, **st, their_inc=so.get("inc", 0.0)))
    return teams, out, minutes


def names(rid):
    return {t: (n, sk, w) for t, n, sk, w in rdb.execute(
        "select team,name,skill,won from teams where replay_id=?", (rid,))}


def one(pre, only=None):
    rid = db.execute("select replay_id from d_meta where replay_id like ?", (pre + "%",)).fetchone()[0]
    r = game(rid)
    if not r:
        print("not a 1v1 with two starts")
        return
    teams, out, minutes = r
    nm = names(rid)
    mp = rdb.execute("select map,minutes from replays where id=?", (rid,)).fetchone() or ("?", 0)
    print(f"{rid[:20]} {mp[0]} {mp[1]:.0f} min")
    for t in teams:
        n = nm.get(t, ("?", 0, 0))
        print(f"  team {t}: {n[0]} ({n[1]}{', won' if n[2] else ''})")
    print(f"\n{'time':>6} team {'decision':<7} {'what':<34} {'income':>6} {'theirs':>6} {'own army':>8} "
          f"{'seen now':>8} {'seen 60s':>8} {'truth':>7} seen tier")
    for e in out:
        if only is not None and e["t"] != only:
            continue
        print(f"{e['s'] // 60:3d}:{e['s'] % 60:02d} {e['t']:4d} {e['kind']:<7} {e['what'][:34]:<34} {e['inc']:6.1f} "
              f"{e['their_inc']:6.1f} {e['own']:8.0f} {e['seen']:8.0f} {e['seen60']:8.0f} {e['truth']:7.0f} "
              f"T{e['tier_seen']}")
    print(f"\nminute by minute: the army's metal in their half (forward), against what was seen and what was there")
    print(f"{'min':>4} team {'income':>6} {'theirs':>6} {'own army':>8} {'forward':>7} {'seen now':>8} {'seen 60s':>8} {'truth':>7}")
    for e in minutes:
        if only is not None and e["t"] != only:
            continue
        print(f"{e['m']:4d} {e['t']:4d} {e['inc']:6.1f} {e['their_inc']:6.1f} {e['own']:8.0f} {e['forward']:7.0%} "
              f"{e['seen']:8.0f} {e['seen60']:8.0f} {e['truth']:7.0f}")


def best(n):
    deep = {r[0] for r in db.execute("select replay_id from d_meta")}
    rows = [r for r in rdb.execute(
        "select t.replay_id,t.team,t.skill,t.name from teams t join replays r on r.id=t.replay_id "
        "where r.format='1v1' and t.won=1 order by t.skill desc") if r[0] in deep][:n]
    pool = collections.defaultdict(lambda: collections.defaultdict(list))
    for rid, wt, sk, nm in rows:
        r = game(rid)
        if not r:
            continue
        for e in r[2]:
            side = "winner" if e["t"] == wt else "loser"
            p = pool[(f"min {e['m'] // 5 * 5:02d}-{e['m'] // 5 * 5 + 4:02d}", side)]
            p["army/seen60"].append(e["own"] / max(e["seen60"], 1.0))
            p["army/truth"].append(e["own"] / max(e["truth"], 1.0))
            p["income/theirs"].append(e["inc"] / max(e["their_inc"], 0.1))
            p["minute"].append(e["forward"])
            p["blind"].append(1.0 if e["seen60"] <= 0 else 0.0)
        for e in r[1]:
            side = "winner" if e["t"] == wt else "loser"
            p = pool[(e["kind"], side)]
            p["army/seen60"].append(e["own"] / max(e["seen60"], 1.0))
            p["army/truth"].append(e["own"] / max(e["truth"], 1.0))
            p["income/theirs"].append(e["inc"] / max(e["their_inc"], 0.1))
            p["minute"].append(e["s"] / 60)
            p["blind"].append(1.0 if e["seen60"] <= 0 else 0.0)
    print(f"{len(rows)} best 1v1 winners' deep replays; quartiles (25% / median / 75%) at each decision; for the "
          f"'min' rows (every minute, pooled by 5) the first column is the forward share, not the minute")
    for (k, side), p in sorted(pool.items()):
        def q(v):
            v = sorted(v)
            return f"{v[len(v) // 4]:6.2f} {v[len(v) // 2]:6.2f} {v[3 * len(v) // 4]:6.2f}"
        print(f"  {k:<7} {side:<6} n={len(p['minute']):4d}  minute {q(p['minute'])} | army/seen60 {q(p['army/seen60'])} "
              f"| army/truth {q(p['army/truth'])} | income/theirs {q(p['income/theirs'])} | nothing seen "
              f"{sum(p['blind']) / len(p['blind']):.0%}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        print(__doc__)
    elif a[0] == "--best":
        best(int(a[1]))
    else:
        one(a[0], int(a[a.index("--team") + 1]) if "--team" in a else None)

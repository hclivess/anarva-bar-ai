"""The commander's risk as priced (`com_risk` over `stake`, on its picks and its rescues) against what stood on the trip.

For every job the commander weighed, the trip is walked again in the game's truth (`truth.txt` of a memory game, the
recorder's `live_track.txt` of a real one, 1v1s only, or an older one's deep capture `ours-<run>`): straight from where it
stood to the site at its speed, the job's seconds there, and back home. Every armed ground unit of theirs that came within
NEAR of it on the way is who it would have met, all of them together, and the square law of the two (`army::share`) says what
share of its life they cost. Units that would have turned to it but never came near are not in it: the truth is of the game as
it was played, so a trip not made reads low by those.

  python -I tools/com_close.py runs/sim/pr_3 [more...] [--to 10:00] [--list]
  --log <file>  reads the forecasts of a replay of that one game (`decide <game> --grep com_risk`) in place of the game's
                own: another version's prices for the same trips, closed against the same truth
"""
import collections
import math
import os
import re
import sqlite3
import sys

NEAR = 450.0  # the commander's own sight (`los` of armcom): what comes nearer is a fight, not a sighting


def defs_of(log):
    """hp, damage a second, speed and cost of every unit, from the game's `[ANV-DEF]` lines"""
    out = {}
    for ln in log:
        if "[ANV-DEF]" not in ln:
            continue
        m = re.search(r"\[ANV-DEF\] (\S+) hp=(\d+) m=(\d+) e=\d+ spd=([\d.]+)(.*)", ln)
        if not m:
            continue
        dps = 0.0
        for w in re.findall(r":d([\d.]+):x(\d+):t([\d.]+):a\d+:m\d+(\S*?)(?:,|\s|$)", m[5]):
            if "sub" in w[3] or "manual" in w[3]:
                continue
            dps += float(w[0]) * int(w[1]) / max(float(w[2]), 0.03)
        out[m[1]] = (float(m[2]), dps, float(m[4]), float(m[3]))
    return out


def lost_share(com, them, defs):
    """The commander's share lost against them all: the square law's strengths, as `army::share` reads them"""
    if not them:
        return 0.0
    hp, dps = defs[com][:2]
    a = hp * dps
    b = sum(defs[d][0] for d in them) * sum(defs[d][1] for d in them)
    return b * b / (a * a + b * b) if a + b > 0 else 0.0


def forecasts(log, com, to):
    """(frame, what, site, seconds on the job, priced share, foes known there) of each option weighed with its risk"""
    for ln in log:
        if "[ANV-BELOW]" in ln or "[ANV-PICK]" in ln:
            m = re.search(r"f=(\d+) u=(\d+)", ln)
            if not m or m[2] != com or int(m[1]) > to:
                continue
            for o in ln.split(" ; "):
                s = re.search(r"(\S+)@(-?\d+),(-?\d+) v=", o)
                r = re.search(r"\[com_risk=([-\d.]+) .*?stake=([\d.]+)", o)
                t = re.search(r" tb=([\d.]+)", o)
                if s and r and float(r[2]) > 0:
                    yield int(m[1]), s[1], (float(s[2]), float(s[3])), float(t[1]) if t else 0.0, float(r[1]) / float(r[2])


DEEP = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "runs", "replays_deep.db")


def truth_of(root, to, defs, log, deep=DEEP):
    """(our commander's id in the log and its def, its home, its place by frame, their armed units' places by frame) as the game was"""
    at, com, home, foes = {}, None, None, collections.defaultdict(list)
    if os.path.exists(root + "/truth.txt"):
        with open(root + "/truth.txt", errors="replace") as h:
            for ln in h:
                p = ln.split()
                if p[0] == "born" and com is None and p[2] == "0" and p[4].endswith("com"):
                    com, home = (p[3], p[4]), (float(p[5]), float(p[6]))
                elif com and p[0] == "bpos" and p[3] == com[0]:
                    at[int(p[1])] = (float(p[5]), float(p[6]))
                elif p[0] == "pos" and p[2] == "1" and int(p[1]) <= to + 9000 and p[4] in defs:
                    foes[int(p[1])].append((p[3], p[4], float(p[5]), float(p[6]), None))
        return com, home, at, foes
    # a real game: every moving unit's place each 2 s, both sides, whoever saw it, as the recorder wrote it while it was played
    track = root + "/LuaUI/Config/live_track.txt"
    if os.path.exists(track):
        first = next((m[1] for m in (re.search(r"\[ANV-PICK\] f=\d+ u=(\d+)", x) for x in log) if m), None)
        with open(track, encoding="utf-8", errors="replace") as h:
            return tracked(h, first, to, defs)
    # an older one: its deep capture
    run = os.path.basename(os.path.dirname(os.path.abspath(root)))
    db = sqlite3.connect("file:" + deep.replace("\\", "/") + "?mode=ro", uri=True, timeout=900)
    who = {u: (d, t) for u, d, t in db.execute("select u,def,team from d_unit where replay_id=? order by born_f desc", ("ours-" + run,))}
    # the capture numbers units its own way; the log's number is that of the first pick, which is always the commander's
    mine = next((u for u, (d, t) in who.items() if t == 0 and d.endswith("com")), None)
    first = next((m[1] for m in (re.search(r"\[ANV-PICK\] f=\d+ u=(\d+)", x) for x in log) if m), None)
    if mine is not None and first:
        com = (first, who[mine][0])
    for f, u, x, z, los in db.execute("select f,u,x,z,los from d_pos where replay_id=? order by f", ("ours-" + run,)):
        d, t = who.get(u, (None, 0))
        if u == mine:
            at[f] = (x, z)
            home = home or (x, z)
        elif t != 0 and f <= to + 9000 and armed_walker(defs.get(d)):
            foes[f].append((str(u), d, x, z, los or 0))
    db.close()
    return com, home, at, foes


def tracked(lines, first, to, defs):
    """`truth_of` from the recorder's rows (`live_track.txt`): our commander is the unit of number `first`, theirs are the units
    of other teams (a team game's allies are told apart by nobody here: read 1v1s with it). A look stands for the two seconds
    from it, so a trip's every second finds one"""
    at, com, home, foes, team, rows, f = {}, None, None, collections.defaultdict(list), None, [], 0
    for ln in lines:
        c = ln.rstrip("\n").split("\t")
        if c[0] == "F" and len(c) == 2:
            f = int(c[1]) // 30 * 30
        elif c[0] == "U" and len(c) == 9 and f <= to + 9000:
            p = (float(c[4]), float(c[5]))
            if c[1] == first:
                com, home, team = (first, c[3]), home or p, c[2]
                at[f] = at[f + 30] = p
            elif armed_walker(defs.get(c[3])):
                rows.append((f, c[2], (c[1], c[3], *p, None)))
    for f, t, u in rows:
        if t != team:
            foes[f].append(u)
            foes[f + 30].append(u)
    return com, home, at, foes


def dies(com, them, defs):
    """Whether the commander loses the fight against them all: only then is its stake, the game, gone"""
    hp, dps = defs[com][:2]
    return sum(defs[d][0] for d in them) * sum(defs[d][1] for d in them) > hp * dps


def armed_walker(d):
    """Whether a unit (`defs_of`) both moves and shoots: what a trip can be met by"""
    return bool(d) and d[1] > 0 and d[2] > 0


def main():
    names, to, listed, other, a = [], 1 << 30, False, None, sys.argv[1:]
    while a:
        x = a.pop(0)
        if x == "--to":
            m, s = a.pop(0).split(":")
            to = (int(m) * 60 + int(s)) * 30
        elif x == "--log":
            other = a.pop(0)
        elif x == "--list":
            listed = True
        else:
            names.append(x)
    missed = collections.Counter()
    bins = collections.defaultdict(lambda: [0, 0.0, 0.0, 0, 0])
    for name in names:
        root = name.rstrip("/\\")
        root = root if root.endswith("g00") else root + "/g00"
        with open(root + "/infolog.txt", errors="replace") as h:
            log = [x for x in h if "[ANV-" in x]
        defs = defs_of(log)
        com, home, at, foes = truth_of(root, to, defs, log)
        if not com or not at:
            print(f"{name}: no record of where our commander was (a real game needs `game_view.py capture`)")
            continue
        if other:
            with open(other, errors="replace") as h:
                log = [x for x in h if "[ANV-" in x]
        speed = defs[com[1]][2]
        n = 0
        for f, what, site, busy, priced in forecasts(log, com[0], to):
            f0 = f // 30 * 30
            here = at.get(f0) or at.get(f0 - 30) or at.get(f0 + 30)
            if not here:
                continue
            legs, t, met = [(here, site, math.dist(here, site) / speed), (site, site, busy), (site, home, math.dist(site, home) / speed)], 0.0, {}
            for a0, b0, secs in legs:
                for s in range(int(secs) + 1):
                    k = min(s / secs, 1.0) if secs > 0 else 1.0
                    x, z = a0[0] + (b0[0] - a0[0]) * k, a0[1] + (b0[1] - a0[1]) * k
                    for u, d, ux, uz, _ in foes.get(f0 + int(t + s) * 30, ()):
                        if math.hypot(ux - x, uz - z) <= NEAR:
                            met[u] = d
                t += secs
            # how we knew each of the foes met, the second the trip was weighed (a real game's recording tells it)
            then = {u: los for u, _, _, _, los in foes.get(f0, ())}
            knew = collections.Counter("not built" if u not in then else "?" if then[u] is None else "seen" if then[u] & 1 else "radar" if then[u] & 2 else "unseen" for u in met)
            truth = lost_share(com[1], list(met.values()), defs)
            b = bins[min(int(priced * 5), 6) if priced > 0 else -1]
            b[0] += 1
            b[1] += priced
            b[2] += truth
            b[3] += bool(met)
            b[4] += dies(com[1], list(met.values()), defs)
            if priced < 0.2 and truth > 0.5:
                missed.update(knew)
            n += 1
            if listed and priced > 0:
                print(f"  {root.split('/')[-2]} f={f} {what}@{site[0]:.0f},{site[1]:.0f} trip={t:.0f}s priced={priced:.2f} true={truth:.2f} met={dict(collections.Counter(met.values()))} knew={dict(knew)}")
        print(f"{name}: {n} trips weighed")
    print("priced share of the stake   trips  mean priced  mean true  trips that met a fighter  trips it would have died on")
    for b in sorted(bins):
        n, p, t, m, lost = bins[b]
        lab = "0" if b < 0 else (f"{b*0.2:.1f}-{b*0.2+0.2:.1f}" if b < 6 else "1.2+")
        print(f"{lab:>24} {n:7d} {p/n:12.2f} {t/n:10.2f} {m:8d} ({m/n:.0%}) {lost:8d} ({lost/n:.0%})")
    n, p, t = (sum(b[i] for b in bins.values()) for i in range(3))
    if n:
        print(f"{'all':>24} {n:7d} {p/n:12.2f} {t/n:10.2f}   true over priced {t/max(p,1e-9):.2f}")
    if missed:
        print("foes met on trips priced under 0.2 that truly cost over 0.5, as we knew them when it was weighed: " + ", ".join(f"{k} {v}" for k, v in missed.most_common()))


if __name__ == "__main__":
    main()

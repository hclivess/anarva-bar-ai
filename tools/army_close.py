"""army_close.py <infolog>...: the plan's army forecast (`[ANV-PLANARMY]`, read by `plan_held`) closed with the fighters made.

At each half minute, for the forecast in force then (the last one told, its turn to the army moved to the first lab's finish
as `Brain` moves it): the fighter metal it says our labs make in the next 60 and 120 s, less the seconds booked for the
constructors given till then (`[ANV-PLANCON]`, `est/hold.rs` `army_by`; a game from before that line has none), against the
fighter metal finished in those seconds, and the constructor metal the labs made instead. Printed per span of the game,
with how many forecasts land within half to twice, over and under.
"""
import re
import sqlite3
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def costs():
    """name -> (metal, "fighter" or "constructor") for the mobile kinds, from the captured unit defs"""
    db = sqlite3.connect(f"file:{(ROOT / 'runs/replays_deep.db').as_posix()}?mode=ro", uri=True, timeout=900)
    out = {}
    for name, metal, armed, builder, static in db.execute("select name,cost_m,armed,builder,static from unitdefs"):
        if not static and (armed or builder):
            out[name] = (metal, "constructor" if builder else "fighter")
    return out


# the plants and labs whose finish turns the plan to its army
LABS = {f"{side}{lab}" for side in ("arm", "cor") for lab in ("lab", "vp", "ap", "alab", "avp", "aap", "sy", "asy", "hp")}


def by(p, at, cons=()):
    """the fighter metal forecast `p` = (from, pace, stand, set) counts by the second `at`, less the constructors `cons`
    [(begun, seconds, share of our labs)]: `army_by` of `est/hold.rs`"""

    def part(start, pace):
        lost = sum(share * max(min(at, s + secs) - max(start, s), 0.0) for s, secs, share in cons)
        return pace * max(max(at - start, 0.0) - lost, 0.0) if pace else 0.0

    return part(p[0], p[1]) + part(p[3], p[2])


def said(p, now, ahead, cons=()):
    """the fighter metal forecast `p` says is made between `now` and `ahead` seconds on: what it counts by then less what it
    counts by now. The whole count was set against the next seconds' fighters at first, and read every forecast too hopeful"""
    return by(p, now + ahead, cons) - by(p, now, cons)


def verdict(told, made):
    """over, under or near: near is within half to twice, and nothing said and nothing made"""
    if told <= 0 and made <= 0:
        return "near"
    if told > 2 * made:
        return "over"
    return "under" if made > 2 * told else "near"


def read(lines, cost):
    """the forecasts [(second, (from, pace, stand, set))], the units made [(second, metal, what)] and the constructors booked
    [(second told, (begun, seconds, share))] of one infolog"""
    plans, made, cons = [], [], []
    for line in lines:
        m = re.search(r"\[ANV-PLANCON\] f=(-?\d+) .*begun=(\S+) secs=(\S+) share=(\S+)", line)
        if m:
            cons.append((int(m[1]) / 30, (float(m[2]), float(m[3]), float(m[4]))))
            continue
        m = re.search(r"\[ANV-PLANARMY\] f=(-?\d+) from=(\S+) pace=(\S+) stand=(\S+)", line)
        if m:
            now = int(m[1]) / 30
            plans.append((now, (float(m[2]), float(m[3]), float(m[4]), now)))
            continue
        m = re.search(r"\[ANV\] built (\S+) t=(\d+)s", line)
        if m and m[1] in LABS and plans and plans[-1][1][0] > float(m[2]):
            # a lab stands: the turn to the army is now (`mod.rs`, a lab finished)
            now, p = float(m[2]), plans[-1][1]
            plans.append((now, (now, *p[1:])))
        elif m and m[1] in cost and not m[1].endswith("com"):
            made.append((float(m[2]), *cost[m[1]]))
    return plans, made, cons


def close(plans, made, cons, ahead, every=30):
    """the forecast in force at each half minute: (second, fighter metal told, fighter metal made, constructor metal made)"""
    out = []
    end = max((t for t, *_ in made), default=0)
    now = every
    while now + ahead <= end:
        force = [p for t, p in plans if t <= now]
        if force:
            got = {k: sum(c for t, c, what in made if what == k and now < t <= now + ahead) for k in ("fighter", "constructor")}
            booked = [c for t, c in cons if t <= now]
            out.append((now, said(force[-1], now, ahead, booked), got["fighter"], got["constructor"]))
        now += every
    return out


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    cost = costs()
    games = [read(open(p, encoding="utf8", errors="replace"), cost) for p in sys.argv[1:]]
    for ahead in (60, 120):
        rows = [r for g in games for r in close(*g, ahead)]
        print(f"{ahead} s ahead, {len(games)} games")
        for lo, hi in ((0, 120), (120, 240), (240, 360), (360, 600), (600, 900), (900, 1e9)):
            part = [r for r in rows if lo <= r[0] < hi]
            if not part:
                continue
            v = [verdict(r[1], r[2]) for r in part]
            told, got, con = (sum(r[i] for r in part) for i in (1, 2, 3))
            print(f"  from {lo // 60}:00  n={len(part):3} told {told:7.0f} made {got:7.0f} ({told / max(got, 1):.2f}x)"
                  f" constructors {con:6.0f}  near {v.count('near')} over {v.count('over')} under {v.count('under')}")

"""Each army fight's forecast closed with what happened (CLAUDE.md: "Close every forecast with what happened").

The army sets out on an attack with the fight it foresees there (`[ANV-STANCE] ... strike ... ours= theirs= lost=
killed=`, `brain/army.rs` where the attack book opens it, `att_open`) and who went (`[ANV-SENT] members=`). The lines'
first writer, `brain/stance.rs`, left the build on 12-19 and nothing was closed until 2026-12-21. This sets that
forecast against the game:
- lost: the metal of the members that died from the order to the walk's and the fight's end, or to the squad's next
  act when sooner (`[ANV] lost ... u=`);
- killed: the metal of theirs that died in that time within the walk's length of the place (`[ANV] killed ... at=`),
  at least the reach a fight spreads over (`SPREAD`, a measuring choice of this tool, not of the AI).

Usage: python -I tools/fight_close.py <run dir>... [--worst N]
Prints, per game and all together: the fights sent, what each side was forecast to lose and what it lost, and the
fights whose losses ran farthest over their forecast.
"""
import math
import os
import re
import sys

STANCE = re.compile(r"\[ANV-STANCE\] f=(\d+) squad=#(\d+) n=(\d+) at=\((-?\d+),(-?\d+)\) (strike|defend|intercept|hunt|post) to=\((-?\d+),(-?\d+)\) #(\d+)"
                    r" rate=\S+ gain=(-?\d+) walk=(\d+)s fight=(\d+)s ours=(\d+) theirs=(\d+) lost=(\d+) killed=(\d+)")
SENT = re.compile(r"\[ANV-SENT\] f=(\d+) squad=#(\d+) members=([\d,]+)")
LOST = re.compile(r"\[ANV\] lost (\w+) t=\d+s by=(\w+|-) at=\((-?\d+),(-?\d+)\) f=(\d+) u=(\d+)(?: kid=-?\d+ since=(-?\d+))?")
KILLED = re.compile(r"\[ANV\] killed (\w+) t=\d+s at=\((-?\d+),(-?\d+)\) f=(\d+)")
DEF = re.compile(r"\[ANV-DEF\] (\w+) hp=\S+ m=([\d.]+)")
FPS = 30
# the reach a fight spreads over, for the kills counted to it: a measuring choice of the tool (the longest common
# direct-fire reach, a Rogue's or a Stout's, is a few hundred)
SPREAD = 500.0


def close(path):
    """Every fight sent in the infolog at `path`, its forecast and what happened (`close_text`)"""
    with open(path, encoding="utf-8", errors="replace") as fh:
        return close_text(fh.read())


def close_text(text):
    """Every strike and defend the stance sent, as dicts: the forecast (`ours`, `theirs`, `f_lost`, `f_killed`, `walk`,
    `secs`), what happened (`lost`, `killed`, `by`) and whether who went was said (`said`: an `[ANV-SENT]` line)"""
    cost, fights, sent, lost, killed = {}, [], {}, [], []
    for line in text.splitlines():
        if "[ANV" not in line:
            continue
        if m := DEF.search(line):
            cost[m.group(1)] = float(m.group(2))
        elif m := STANCE.search(line):
            g = m.groups()
            fights.append(dict(f=int(g[0]), squad=g[1], n=int(g[2]), at=(int(g[3]), int(g[4])), act=g[5],
                               to=(int(g[6]), int(g[7])), target=g[8], walk=int(g[10]), secs=int(g[11]),
                               ours=int(g[12]), theirs=int(g[13]), f_lost=int(g[14]), f_killed=int(g[15])))
        elif m := SENT.search(line):
            sent[(int(m.group(1)), m.group(2))] = set(m.group(3).split(","))
        elif m := LOST.search(line):
            lost.append((int(m.group(5)), m.group(6), m.group(1), m.group(2), int(m.group(7)) if m.group(7) else None))
        elif m := KILLED.search(line):
            killed.append((int(m.group(4)), (int(m.group(2)), int(m.group(3))), m.group(1)))
    # a fight ends at its walk's and its fight's end, or sooner when the squad is given another act: what it lost after
    # belongs to that act's forecast
    nxt = {}
    for x in reversed(fights):
        x["next"] = nxt.get(x["squad"])
        nxt[x["squad"]] = x["f"]
    out = []
    for x in fights:
        x["said"] = (x["f"], x["squad"]) in sent
        members = sent.get((x["f"], x["squad"]), set())
        end = x["f"] + (x["walk"] + x["secs"]) * FPS
        if x["next"] is not None:
            end = min(end, x["next"])
        reach = max(math.dist(x["at"], x["to"]), SPREAD)
        gone = [(k, by, since) for (f, u, k, by, since) in lost if x["f"] <= f <= end and u in members]
        # what was lost to a killer we knew when the fight was sent (the forecast could count it), to one we came to
        # know only after, and to one the engine never named to us (`by=-`). The last says nothing of what we knew: it
        # was counted as unknown, and v1a81's strikes read as 40k metal lost to foes never scouted (2026-12-23)
        x["lost_known"] = sum(cost.get(k, 0.0) for k, _, s in gone if s is not None and 0 <= s <= x["f"])
        x["lost_unnamed"] = sum(cost.get(k, 0.0) for k, by, s in gone if s is not None and by == "-")
        x["lost_unknown"] = sum(cost.get(k, 0.0) for k, by, s in gone if s is not None and by != "-" and not 0 <= s <= x["f"])
        took = [k for (f, p, k) in killed if x["f"] <= f <= end and math.dist(p, x["to"]) <= reach]
        x["lost"] = sum(cost.get(k, 0.0) for k, _, _ in gone)
        x["killed"] = sum(cost.get(k, 0.0) for k in took)
        x["by"] = sorted({by for _, by, _ in gone})
        out.append(x)
    return out


def show(name, xs, worst):
    if not xs:
        print(f"{name}: no fight sent")
        return
    fl = sum(x["f_lost"] for x in xs)
    fk = sum(x["f_killed"] for x in xs)
    al = sum(x["lost"] for x in xs)
    ak = sum(x["killed"] for x in xs)
    print(f"{name}: {len(xs)} fights sent; forecast lost {fl:.0f} killed {fk:.0f}; happened lost {al:.0f} killed {ak:.0f}"
          f" (lost {al / max(fl, 1):.2f}x the forecast, killed {ak / max(fk, 1):.2f}x); of the lost, to foes known when"
          f" sent {sum(x.get('lost_known', 0) for x in xs):.0f}, unknown then {sum(x.get('lost_unknown', 0) for x in xs):.0f},"
          f" killer not named {sum(x.get('lost_unnamed', 0) for x in xs):.0f}")
    for x in sorted(xs, key=lambda x: x["f_lost"] - x["lost"])[:worst]:
        print(f"   f={x['f']} {x['f'] // 1800}:{x['f'] // 30 % 60:02d} {x['act']} #{x['target']} n={x['n']}"
              f" walk={x['walk']}s ours={x['ours']} theirs={x['theirs']}: lost {x['lost']:.0f} (forecast {x['f_lost']}),"
              f" killed {x['killed']:.0f} (forecast {x['f_killed']}) by {','.join(x['by']) or '-'}"
              f" [known {x.get('lost_known', 0):.0f} unknown {x.get('lost_unknown', 0):.0f} not named {x.get('lost_unnamed', 0):.0f}]")


def main():
    args = sys.argv[1:]
    worst = 5
    if "--worst" in args:
        i = args.index("--worst")
        worst = int(args[i + 1])
        del args[i:i + 2]
    every = []
    for d in args:
        # a run (runs/v1a71), its game (runs/v1a71/g00, as overview.py passes it) or the infolog itself
        b = d.rstrip("/\\")
        p = b if b.endswith(".txt") else b + "/infolog.txt" if os.path.exists(b + "/infolog.txt") else b + "/g00/infolog.txt"
        xs = close(p)
        show(d, xs, worst)
        every += xs
    if len(args) > 1:
        show("all", every, worst)


if __name__ == "__main__":
    main()

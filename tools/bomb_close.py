"""Close every bomber run's forecast against what happened (`[ANV-BOMB]`, `Brain::bomb_run`).

A run is sent with its forecast: the building it bombs, its worth, the bombers' loss in metal, those lost before the drop,
the building's health and one bomber's pass. Its `end` line says whether the building is gone from what we know, how many
bombers came through, one bomber's metal and the damage no known gun accounts for (`unseen=`). Both lines are the game's
own, so a real game closes too; it crashed on every real game until 2026-12-25, wanting the memory games' truth.txt. Where
that file is, the bombers' own kills are told besides (`by us`): a building can be gone by another's hand.

Usage: python -I tools/bomb_close.py runs/v1a96 [runs/sim/kd_1 ...]
"""
import re
import sys
from pathlib import Path

LINE = re.compile(r"\[ANV-BOMB\] f=(\d+) (send|end) ([^\n]*)")


def num(rest, key):
    """The number a line gives for `key=`, or None: older games lack `value=` and `unseen=`."""
    m = re.search(rf"\b{key}=(-?[\d.]+)", rest)
    return float(m.group(1)) if m else None


def runs(text):
    """Every run of a log as a dict, closed or still out (`end` None). A game of several Anarvās tags its lines `@t<team>`,
    and each team has one run out at a time, so a run is closed by the next `end` of its team."""
    out, open_ = [], {}
    for m in LINE.finditer(text):
        f, rest = int(m.group(1)), m.group(3)
        tag = re.search(r"@(t\d+)", rest)
        team = tag.group(1) if tag else ""
        if m.group(2) == "send":
            s = re.match(r"(\S+)#(\d+)", rest)
            who = re.search(r"members=([\d,]+)", rest)
            open_[team] = r = {"f": f, "team": team, "name": s.group(1), "target": int(s.group(2)), "n": int(num(rest, "n")),
                               "members": [int(x) for x in who.group(1).split(",")], "worth": num(rest, "worth"),
                               "loss": num(rest, "loss"), "end": None}
            out.append(r)
        elif team in open_:
            r = open_.pop(team)
            left = int(re.search(r"left=(\d+)/", rest).group(1))
            r.update(end=f, gone="gone=true" in rest, lost=r["n"] - left, value=num(rest, "value"), unseen=num(rest, "unseen"))
    return out


def kills(g):
    """Who the memory game's truth says died and by whom: unit -> (frame, killer). Empty for a real game."""
    p, dead = g / "truth.txt", {}
    for line in p.read_text(errors="replace").splitlines() if p.exists() else []:
        w = line.split()
        if w and w[0] == "dead" and len(w) >= 10:
            dead[int(w[3])] = (int(w[1]), int(w[8]) if w[8].lstrip("-").isdigit() else -1)
    return dead


def main(args):
    if not args:
        print(__doc__)
        return 2
    n = gone = lost = 0
    took = paid = said = 0.0
    for a in args:
        g = Path(a) / "g00" if (Path(a) / "g00").is_dir() else Path(a)
        rows, dead = runs((g / "infolog.txt").read_text(encoding="utf8", errors="replace")), kills(g)
        print(f"{g}: {len(rows)} runs")
        for r in rows:
            m, s = divmod(r["f"] // 30, 60)
            head = f"  {m}:{s:02d} {r['team']} {r['name']}#{r['target']} n={r['n']} worth={r['worth']:.0f} loss={r['loss']:.0f} -> "
            if r["end"] is None:
                print(head + "still out at the end")
                continue
            td = dead.get(r["target"])
            ours = f" by us={td is not None and r['f'] <= td[0] <= r['end'] + 30 and td[1] in r['members']}" if dead else ""
            metal = "" if r["value"] is None else f" metal lost={r['lost'] * r['value']:.0f} unseen damage={r['unseen']:.0f}"
            print(head + f"gone={r['gone']}{ours} lost={r['lost']}/{r['n']}{metal} s={(r['end'] - r['f']) // 30}")
            n += 1
            gone += r["gone"]
            lost += r["lost"]
            took += r["worth"] if r["gone"] else 0.0
            paid += r["lost"] * (r["value"] or 0.0)
            said += r["loss"]
    if n:
        print(f"all: {n} runs closed, {gone} targets gone (worth {took:.0f}), {lost} bombers lost ({paid:.0f} metal where the log "
              f"has their value, {said:.0f} forecast)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

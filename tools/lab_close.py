"""Closes the constructors our allied Anarvās buy of each other's advanced labs (`[ANV-TEAM] buy/pay/gave/got`,
brain/team.rs) with what happened, and finds the advanced labs built where an ally's could have served.

  python -I tools/lab_close.py runs/<run>

- Bought: each order, the seconds its lab told and the seconds it took, and the orders never delivered.
- Doubled: an advanced lab begun after an ally's by a team that never asked an ally for a constructor (`alone`; the gate
  `loner`).
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import team_logs

LINE = re.compile(r"\[ANV-TEAM\] f=(\d+) (buy|got|gave|lost|pay) (.*?)@t(\d+)")
BUY = re.compile(r"(\S+) from=(\d+) lab=#(\d+) .*?wait=(\d+)")
BUILT = re.compile(r"\[ANV\] built ((?:arm|cor|leg)a(?:lab|vp|ap|sy)) t=(\d+)s.*?@t(\d+)")

FRAMES = re.compile(r"\[ANV-FRAMES\] f=(\d+) (.*?)@t(\d+)")
LAB = re.compile(r"((?:arm|cor|leg)a(?:lab|vp|ap|sy))@")


def orders(text):
    """Every constructor asked for: the buyer, its def, the ally, the frame, the wait told and the seconds it took (None:
    never came)"""
    out = []
    for f, what, rest, t in LINE.findall(text):
        if what == "buy" and (m := BUY.match(rest)):
            # a team has one order open at a time: asked elsewhere, the first is taken back
            out = [o for o in out if o["by"] != int(t) or o["took"] is not None]
            out.append({"by": int(t), "def": m[1], "of": int(m[2]), "f": int(f), "wait": int(m[4]), "took": None})
        elif what == "got":
            for o in out:
                if o["by"] == int(t) and o["took"] is None:
                    o["took"] = (int(f) - o["f"]) // 30
    return out


def alone(text):
    """The advanced labs a team began after an ally had begun one that was finished, and finished without ever having asked
    an ally for a constructor: (second it was finished, team, lab, the ally, the second the ally's was first seen begun).

    Begun is read from the minute's list of frames (`[ANV-FRAMES]`): a list holding the ally's and not ours says ours came
    later. Finished seconds alone blamed team 1 of v1a99, whose lab was done one second after team 2's"""
    asked, begun = {}, {}
    for f, what, _, t in LINE.findall(text):
        if what == "buy":
            asked.setdefault(int(t), int(f) // 30)
    for f, labs, t in FRAMES.findall(text):
        for d in LAB.findall(labs):
            begun.setdefault((int(t), d), int(f) // 30)
    built = sorted((int(s), int(t), d) for d, s, t in BUILT.findall(text))
    out, had = [], set()
    for s, t, d in built:
        ours = begun.get((t, d))
        if t in had or ours is None:
            continue
        had.add(t)
        # an ally's first advanced lab, begun in an earlier list than ours
        theirs = min(((b, a) for (a, k), b in begun.items() if a != t and b < ours and any(
            a == t0 and k == d0 for _, t0, d0 in built)), default=None)
        if theirs and asked.get(t, s) >= s:
            out.append((s, t, d, theirs[1], theirs[0]))
    return out


def main():
    """Prints a run's shared constructors and its doubled labs"""
    sys.stdout.reconfigure(encoding="utf8")
    text = team_logs.read(sys.argv[1])
    all_ = orders(text)
    print(f"constructors asked of an ally's lab: {len(all_)}, delivered {sum(o['took'] is not None for o in all_)}")
    for o in all_:
        took = "never came" if o["took"] is None else f"came after {o['took']} s"
        print(f"  {o['f'] // 1800}:{o['f'] // 30 % 60:02} team {o['by']} {o['def']} of team {o['of']}, "
              f"the lab free in {o['wait']} s: {took}")
    for s, t, d, a, s0 in alone(text):
        print(f"  {s // 60}:{s % 60:02} team {t} built its own {d}; team {a} had begun one by {s0 // 60}:{s0 % 60:02}, never asked")


if __name__ == "__main__":
    main()

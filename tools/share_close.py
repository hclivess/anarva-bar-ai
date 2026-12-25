"""Closes what our allied Anarvās send each other (`[ANV-TEAM] send`, brain/team.rs) with what happened, and finds what
they should have sent.

  python -I tools/share_close.py runs/<run>

- Sent: how much each team gave and got; and each gift whose giver stood without that resource at the harness's next
  look: the forecast said none of its jobs would ever need it.
- Not sent: each look at which one of our teams had nothing while an ally's store was full (`apart`; the gate `unshared`).
"""
import pathlib
import re
import sys

STATS = re.compile(r"\[HARNESS\] stats f=(\d+) dead=false team=(\d+) .*? m_inc=([\d.]+) e_inc=([\d.]+) "
                   r"m=(-?\d+)/(\d+) e=(-?\d+)/(\d+)")
SEND = re.compile(r"\[ANV-TEAM\] f=(\d+) send ([me])=(\d+) to=(\d+) price=\S+ ours=\S+ lack=\d+ spare=\d+.*?@t(\d+)")
OURS = re.compile(r"\[ANV-SIM\].*@t(\d+)")


def looks(text):
    """The harness's looks at our own teams: {frame: {team: {"m": (income, store, room), "e": ...}}}"""
    ours = {int(t) for t in OURS.findall(text)}
    out = {}
    for f, t, mi, ei, m, ms, e, es in STATS.findall(text):
        if int(t) in ours:
            out.setdefault(int(f), {})[int(t)] = {"m": (float(mi), int(m), int(ms)), "e": (float(ei), int(e), int(es))}
    return out


def sends(text):
    """Every gift: frame, resource, amount, giver, taker"""
    return [{"f": int(f), "res": r, "x": int(x), "to": int(to), "by": int(by)} for f, r, x, to, by in SEND.findall(text)]


def empty(look):
    """Nothing in store: less than a second of its own income"""
    return look[1] < max(look[0], 1.0)


def full(look):
    """The income until its next decision round (10 s, `REDECIDE_FRAMES`) has no room: until then it can give nothing. Read as
    one second's income, v1a98's team 3 at 21:00 with 1,067 of 1,075 metal, beside team 2 with 5, was not full"""
    return look[1] + 10 * look[0] >= look[2]


def apart(text):
    """The looks at which one of ours had none of a resource and an ally a full store of it: (frame, resource, poor, rich)"""
    out = []
    for f, teams in sorted(looks(text).items()):
        for r in "me":
            poor = [t for t, k in teams.items() if empty(k[r])]
            rich = [t for t, k in teams.items() if full(k[r])]
            if f and poor and rich:
                out.append((f, r, poor[0], rich[0]))
    return out


def regrets(text):
    """The gifts whose giver had none left at the next look, though it was to never need it"""
    at = looks(text)
    out = []
    for s in sends(text):
        nxt = min((f for f in at if f > s["f"] and s["by"] in at[f]), default=None)
        if nxt is not None and empty(at[nxt][s["by"]][s["res"]]):
            out.append(s)
    return out


def main():
    """Prints a run's gifts and what was left unshared"""
    sys.stdout.reconfigure(encoding="utf8")
    p = pathlib.Path(sys.argv[1])
    p = p / "infolog.txt" if (p / "infolog.txt").exists() else p / "g00" / "infolog.txt"
    text = p.read_text(encoding="utf8", errors="replace")
    ss, bad, gap = sends(text), regrets(text), apart(text)
    for r, name in (("m", "metal"), ("e", "energy")):
        mine = [s for s in ss if s["res"] == r]
        by = ", ".join(f"team {t} {sum(s['x'] for s in mine if s['by'] == t)} given {sum(s['x'] for s in mine if s['to'] == t)} got"
                       for t in sorted({s["by"] for s in mine} | {s["to"] for s in mine}))
        print(f"{name}: {len(mine)} gifts, {sum(s['x'] for s in mine)} in all{': ' + by if by else ''}")
        print(f"  the giver had none left at the next look: {sum(s['res'] == r for s in bad)} of {len(mine)}")
        at = [g for g in gap if g[1] == r]
        print(f"  one of ours empty while an ally's store was full: {len(at)} looks" +
              (": " + ", ".join(f"{f // 1800}:{f // 30 % 60:02} team {a} beside {b}" for f, _, a, b in at[:8]) if at else ""))


if __name__ == "__main__":
    main()

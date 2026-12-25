"""Closes the help our allied Anarvās give each other (`[ANV-TEAM] help`, brain/army.rs) with what happened, and finds who
was left to fall alone.

  python -I tools/help_close.py runs/<run>

- Helped: each raider at an ally's buildings a team sent fighters to, whose base it was, and whether it died and when.
- Left alone (`deserted`; the gate of that name): a minute in which one of our teams lost more metal in buildings than it
  kept, no ally sent fighters to its ground in that minute or the one before, and an ally's army was worth more than what
  fell. Whether that army could have come in time is not judged here: read it from the map.
"""
import pathlib
import re
import sys

STATS = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=(\d+) .*?army_m=(\d+) static_m=(\d+)")
HELP = re.compile(r"\[ANV-TEAM\] f=(\d+) help #(\d+) (\S+) at \((-?\d+),(-?\d+)\) n=(\d+).*?@t(\d+)")
KILLED = re.compile(r"\[ANV\] killed \w+ t=\d+s at=\S+ f=(\d+) u=(\d+)")
SITE = re.compile(r"\[ANV-GO\] f=\d+ u=\d+ \w+@(-?\d+),(-?\d+) .*?@t(\d+)")
OURS = re.compile(r"\[ANV-SIM\].*@t(\d+)")


def helps(text):
    """Every help told: frame, raider, its kind, how many went, who sent them, and whose site is nearest to the raider"""
    sites = [(int(x), int(z), int(t)) for x, z, t in SITE.findall(text)]
    died = {}
    for f, u in KILLED.findall(text):
        died.setdefault(int(u), int(f))
    out = []
    for f, e, kind, x, z, n, by in HELP.findall(text):
        f, x, z, by = int(f), int(x), int(z), int(by)
        near = min((s for s in sites if s[2] != by), key=lambda s: (s[0] - x) ** 2 + (s[1] - z) ** 2, default=None)
        dead = died.get(int(e))
        out.append({"f": f, "e": int(e), "kind": kind, "n": int(n), "by": by, "to": near and near[2],
                    "died": dead if dead is not None and dead >= f else None})
    return out


def deserted(text):
    """The minutes a team of ours fell alone: (frame, team, metal of buildings lost, metal kept, the ally, its army)"""
    ours = {int(t) for t in OURS.findall(text)}
    looks = {}
    for f, t, army, static in STATS.findall(text):
        if int(t) in ours:
            looks.setdefault(int(f), {})[int(t)] = (int(army), int(static))
    came = helps(text)
    frames = sorted(looks)
    out = []
    for i in range(1, len(frames)):
        was, now = looks[frames[i - 1]], looks[frames[i]]
        since = frames[max(i - 2, 0)]
        for t in now.keys() & was.keys():
            kept = now[t][1]
            lost = was[t][1] - kept
            army, ally = max(((a, o) for o, (a, _) in was.items() if o != t), default=(0, None))
            if lost > kept and army > lost and not any(h["to"] == t and since <= h["f"] <= frames[i] for h in came):
                out.append((frames[i], t, lost, kept, ally, army))
    return out


def main():
    """Prints a run's help and who was left alone"""
    sys.stdout.reconfigure(encoding="utf8")
    p = pathlib.Path(sys.argv[1])
    p = p / "infolog.txt" if (p / "infolog.txt").exists() else p / "g00" / "infolog.txt"
    text = p.read_text(encoding="utf8", errors="replace")
    hs = helps(text)
    dead = sorted((h["died"] - h["f"]) / 30 for h in hs if h["died"] is not None)
    print(f"help sent to allies: {len(hs)} raiders, {len(dead)} of them died" +
          (f", the middle one after {dead[len(dead) // 2]:.0f} s" if dead else ""))
    for by, to in sorted({(h["by"], h["to"]) for h in hs}, key=str):
        k = [h for h in hs if (h["by"], h["to"]) == (by, to)]
        print(f"  team {by} for team {to}: {len(k)} raiders, {sum(h['died'] is not None for h in k)} died")
    gone = deserted(text)
    print(f"teams left to fall alone: {len(gone)} minutes")
    for f, t, lost, kept, ally, army in gone:
        print(f"  {f // 1800}:{f // 30 % 60:02} team {t} lost {lost} metal of buildings and kept {kept}; "
              f"team {ally} had an army of {army}")


if __name__ == "__main__":
    main()

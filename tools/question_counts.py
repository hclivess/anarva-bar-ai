"""Every question and distance check of a replayed game, kept for the live page (docs/question_counts.json).

    python -I tools/question_counts.py <version> <commit> v1a80=<trace> v1a94=<trace>

No game played so far logs its distance checks: the count is newer than all of them. What is known comes from replaying
two real games with `decide --trace`, whose lines this reads: `[ANV-TIME] jobs` for the minutes, `[TRACE]`, `[DISTANCE]`
and `[PART]` for who asked. A version told again replaces its old numbers; only the last one keeps its askers. The owner,
2026-12-24: "reflect all the hidden questions on the site" / "leave nothing out" / "are those 40 milion questions
docunented on the page?"
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KEPT = os.path.join(ROOT, "docs", "question_counts.json")
SHOWN = 40   # lines and decisions listed one by one, a display setting; the rest are summed and said


def asked_names(jobs):
    """The names that are questions, told by the log itself: `Brain::tally` writes each as `name` and as `name@who`, so
    a log of any version tells its own, where the checkout's list of names knows only the code it stands in"""
    return {k.split("@", 1)[0] for k in re.findall(r"(\S+?@\S*?)=\d+/\d+", jobs) if not k.startswith("q:")}


def most(rows):
    """The `SHOWN` largest rows (their number stands second), and how many more there are with their sum"""
    rows = sorted(rows, key=lambda r: -r[1])
    return {"top": rows[:SHOWN], "more": len(rows) - len(rows[:SHOWN]), "rest": sum(r[1] for r in rows[SHOWN:])}


def read(text):
    """One trace's numbers: `min` = [distance checks, named questions] of each game minute, with the totals and who
    asked. `parts` overlap (a decision holds the ones made inside it), so they have no sum."""
    minutes = []
    for jobs in re.findall(r"\[ANV-TIME\] f=\d+ jobs ms/calls: ([^\n]*)", text):
        n = {k: int(c) for k, c in re.findall(r"(\S+?)=\d+/(\d+)", jobs)}
        names = asked_names(jobs)
        minutes.append([n.get("distance", 0), sum(c for k, c in n.items() if k in names or
                                                  (k.startswith("ask.") and "@" not in k))])
    lines, kinds = {}, {}
    for n, line in re.findall(r"^\[DISTANCE\] n=(\d+) worst=\S+ (\S+)", text, re.M):
        lines[line] = lines.get(line, 0) + int(n)
    for n, again, kind, line in re.findall(r"^\[TRACE\] n=(\d+) again=(\d+) worst=\S+ (\S+) (\S+)", text, re.M):
        was = kinds.setdefault((kind, line), [0, 0])
        was[0] += int(n)
        was[1] += int(again)
    said = [int(x) for x in re.findall(r"^\[DISTANCE\] all n=(\d+)", text, re.M)[:1] +
            re.findall(r"^\[TRACE\] all n=(\d+)", text, re.M)[:1]]
    if len(said) != 2 or not minutes:
        raise SystemExit("not a whole trace: no [DISTANCE] all, [TRACE] all or [ANV-TIME] jobs line")
    return {"min": minutes, "distances": said[0], "questions": said[1],
            "lines": most([[k, n] for k, n in lines.items()]),
            "kinds": most([[k + " " + ln, n, a] for (k, ln), (n, a) in kinds.items()]),
            "parts": most([[p, int(n), int(r)] for n, r, p in
                           re.findall(r"^\[PART\] n=(\d+) runs=(\d+) in=(\S+)", text, re.M)])}


def add(kept, version, commit, games):
    """`kept` with this version last, and the askers taken off the ones before it"""
    kept = [v for v in kept if v["version"] != version]
    for v in kept:
        for g in v["games"].values():
            for k in ("lines", "kinds", "parts"):
                g.pop(k, None)
    return kept + [{"version": version, "commit": commit, "games": games}]


def load(path=KEPT):
    """The kept versions, oldest first; none before the first is measured"""
    try:
        with open(path, encoding="utf-8") as h:
            return json.load(h)
    except FileNotFoundError:
        return []


if __name__ == "__main__":
    if len(sys.argv) < 4:
        raise SystemExit(__doc__)
    got = {}
    for a in sys.argv[3:]:
        game, path = a.split("=", 1)
        with open(path, encoding="utf-8", errors="replace") as h:
            got[game] = read(h.read())
    new = add(load(), sys.argv[1], sys.argv[2], got)
    with open(KEPT, "w", encoding="utf-8", newline="\n") as h:
        h.write("[\n" + ",\n".join(json.dumps(v, separators=(",", ":")) for v in new) + "\n]\n")
    for game, g in got.items():
        print(game, "distance checks", f"{g['distances']:,}", "worst minute", f"{max(m[0] for m in g['min']):,}",
              "questions", f"{g['questions']:,}", "worst minute", f"{max(m[1] for m in g['min']):,}")

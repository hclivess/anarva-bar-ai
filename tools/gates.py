"""Every gate on one game, each fault told once: the stop gates, the decision gates and the issue gates in one report.

Owner, 2026-12-23: "consolidate the gates, tests and claude.md". Before, a game's faults came out of three tools, and the
decision gate told every fault of the other two again: on 21 games (v1a81-v1a90, cor_n49_0-7, n51_0-3) 421 stop faults
and 895 issue faults were each printed twice, and 847 of the lines only said that a gate had nothing to judge by.

What refuses is unchanged: any fault of a stop gate, or of a decision gate held at 0 (`decision_gate.ZERO`). The rest is
work, the furthest above its bar first (`tools/gate_baseline.json`); a gate with no input is counted, never a pass.

    python -I tools/gates.py runs/<run>                 # the players' games beside each failure, then one line a gate
    python -I tools/gates.py runs/<run> --gate site     # every fault of one gate
    python -I tools/gates.py runs/sim/gate --set        # on a pass, the counts become the new bar (a bar never rises)

Exit code 1 when anything refuses. `stop_gates.py`, `decision_gate.py` and `issue_gates.py` hold the gates themselves."""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import decision_gate  # noqa: E402
import stop_gates  # noqa: E402

WIDTH = 230   # letters of a line, as gate.py cuts them


def refuses(f):
    """whether a fault alone refuses the install: a stop gate's, or one of a decision gate held at 0. The others don't
    (owner, 2026-12-09: "follow your recommendations"): one memory game moves their counts by itself (the same code: site
    14 and 17, reverse 3 and 6, re-order 4 and 1)"""
    return f.get("tool") == "stop" or f["gate"] in decision_gate.ZERO


def grouped(faults):
    """the faults by gate, in the order the game met them, those that refuse apart from the work and the blind"""
    no, work, blind = {}, {}, []
    for f in faults:
        if refuses(f):
            no.setdefault(f["gate"], []).append(f)
        elif f["gate"] == "blind":
            blind.append(f)
        else:
            work.setdefault(f["gate"], []).append(f)
    return no, work, blind


def players(faults):
    """every failure beside the same-map winners up to its second (owner, 2026-12-10: "DO NOT COMPARE THE REPLAY UP TO
    THAT POINT TO A REAL PLAYER, YOU ARE FIRED"), in one table: the last failure's, which holds every minute of the
    others' and, at a failure's own second, nothing its minute does not (v1a90: 25 tables, 300 lines, to 20)"""
    tables = [f for f in faults if (f.get("compare") or ([],))[0]]
    return list(max(tables, key=lambda f: f["secs"])["compare"][0]) if tables else []


def report(faults, bar):
    """the report's lines and whether the game refuses the install. The verdict stands last: gate.py shows a tail"""
    no, work, blind = grouped(faults)
    out = []
    out += players([f for fs in no.values() for f in fs])

    def row(word, g, fs, extra=""):
        f = fs[0]
        return f"{word} [{g}] x{len(fs)}{extra} first {f['when']}  {f['what']}: {f['evidence']}"[:WIDTH]
    out += [row("REFUSES", g, fs) for g, fs in no.items()]
    over = sorted(work.items(), key=lambda kv: bar.get(kv[0], 0) - len(kv[1]))
    out += [row("work", g, fs, f" (bar {bar.get(g, 0)})") for g, fs in over]
    if blind:
        out.append(f"not judged, no input in the record: {len(blind)}")
    out += decision_gate.longest(faults)
    out.append(f"{'FAIL' if no else 'PASS'}: {len(no)} gates refuse, {len(work)} are work")
    return out, bool(no)


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    one = sys.argv[sys.argv.index("--gate") + 1] if "--gate" in sys.argv else None
    if one:
        args.remove(one)
    if len(args) != 1:
        raise SystemExit(__doc__)
    path = args[0] if os.path.isfile(args[0]) else decision_gate.log_of(args[0])
    faults = decision_gate.faults(path)
    if one:
        for f in faults:
            if f["gate"] == one:
                print(f"{f['when']:>6}  {f['what']}: {f['evidence']}")
        return
    try:
        with open(decision_gate.BASE) as fh:
            bar = json.load(fh)
    except (OSError, ValueError):
        bar = None
    lines, no = report(faults, bar or {})
    print("\n".join(lines))
    decision_gate.feed(path)
    if not no and (bar is None or "--set" in sys.argv):
        decision_gate.set_bar(decision_gate.counts(faults), bar)
    sys.exit(1 if no else 0)


if __name__ == "__main__":
    main()

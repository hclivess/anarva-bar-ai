"""Every gate, run backwards on every finished game, real and in memory.

Owner, 2026-12-11: "add a test for every single gate to run it backwards on every finished match real and in memory".

A gate written today is judged against every game already played: the stop gates (`stop_gates.check(back=True)`,
which also reads each game's own order record for `churn` and its `[ANV-ARMY]` lines for `redecide`), the decision
gates (`decision_gate.faults`, read only: the concept book is not fed from here) and the issue gates
(`issue_gates.faults`). What it shows:

  - per gate, how many games fail it, real and in memory, the first game and second it failed at, and the latest game
    that failed it: a gate that every recent game fails is where the work is;
  - gates that never fired on any game: a gate that can't fail is no gate (each is named so it is looked at);
  - `blind`: games whose record can't judge a gate (no order record for `churn`), never a pass.

A game is finished when its infolog shows the end (`[HARNESS] STOP`, `game over`, the sim's summary in `play.txt`)
or nothing was written to it for an hour. Results are kept per game in `runs/gates_back.json`, keyed by the infolog's
and the gate tools' times, so a second run judges only what changed (new games, or a changed gate).

    python -I tools/gates_back.py              # every finished game
    python -I tools/gates_back.py --real       # real games only (--sim: in memory only)
    python -I tools/gates_back.py --gate churn # the games failing one gate, newest first
    python -I tools/gates_back.py --run v1a52  # every gate on one game
"""
import json
import os
import re
import sys
import time
from concurrent.futures import ProcessPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stop_gates  # noqa: E402

ROOT = stop_gates.ROOT
RUNS = os.path.join(ROOT, "runs")
OUT = os.path.join(RUNS, "gates_back.json")
SUM = os.path.join(RUNS, "gates_back_sum.json")   # per gate across games, for the live page
TOOLS = [os.path.join(ROOT, "tools", t) for t in ("stop_gates.py", "decision_gate.py", "issue_gates.py", "composition.py",
                                                    "gates_back.py")]
QUIET = 3600   # seconds without a write after which a game with no end line is taken as finished (a dead game's log)


def games():
    """Every game folder with an infolog: real `runs/<run>/g00`, in memory `runs/sim/<name>/g00` (not the decision
    gate's own `twin_*` sims, which it writes while judging the real ones)."""
    out = []
    for kind, base in (("real", RUNS), ("sim", os.path.join(RUNS, "sim"))):
        for name in sorted(os.listdir(base)):
            if kind == "real" and name == "sim" or name.startswith("twin_"):
                continue
            log = os.path.join(base, name, "g00", "infolog.txt")
            if os.path.isfile(log):
                out.append((kind, name if kind == "real" else "sim/" + name, log))
    return out


def finished(log):
    """the game is over: an end line, the sim's summary, or an hour without a write"""
    if time.time() - os.path.getmtime(log) > QUIET:
        return True
    g00 = os.path.dirname(log)
    if os.path.isfile(os.path.join(g00, "play.txt")):
        return True
    with open(log, "rb") as f:
        f.seek(max(0, os.path.getsize(log) - 20000))
        tail = f.read().decode("utf-8", "replace")
    return bool(re.search(r"\[HARNESS\] STOP|game over|GameOver|Game Over", tail))


def mapname(g00):
    try:
        m = re.search(r"mapname=([^;]+);", open(os.path.join(g00, "script.txt"), encoding="utf-8", errors="replace").read())
    except OSError:
        return stop_gates.MAP
    return m.group(1).strip() if m else stop_gates.MAP


def judge(log):
    """every gate on one finished game: [(tool, gate, when, what, evidence)]"""
    import decision_gate
    import issue_gates
    g00 = os.path.dirname(log)
    mp = mapname(g00)
    out = []
    for tool, run in (("stop", lambda: stop_gates.check(log, mp, back=True)),
                      ("decision", lambda: decision_gate.faults(log)),
                      ("issue", lambda: issue_gates.faults(log, mp))):
        try:
            fs = run()
        except Exception as e:   # a gate that can't read a game says so: never a silent pass
            out.append((tool, "error", "-", f"{type(e).__name__}", str(e)[:200]))
            continue
        for x in fs:
            out.append((tool, x["gate"], x.get("when", "-"), x.get("what", "")[:160], str(x.get("evidence", ""))[:200]))
    return out


def stamp(log):
    return [os.path.getmtime(log)] + [os.path.getmtime(t) for t in TOOLS if os.path.isfile(t)]


def main():
    args = sys.argv[1:]
    want = {"real"} if "--real" in args else {"sim"} if "--sim" in args else {"real", "sim"}
    one = args[args.index("--run") + 1] if "--run" in args else None
    gate = args[args.index("--gate") + 1] if "--gate" in args else None
    try:
        book = json.load(open(OUT))
    except (OSError, ValueError):
        book = {}
    todo, done = [], {}
    for kind, name, log in games():
        if kind not in want or one and name != one or not finished(log):
            continue
        st = stamp(log)
        if book.get(name, {}).get("stamp") == st:
            done[name] = book[name]
        else:
            todo.append((kind, name, log, st))
    print(f"{len(done) + len(todo)} finished games, {len(todo)} to judge ({len(done)} unchanged)", flush=True)
    with ProcessPoolExecutor(max(1, (os.cpu_count() or 2) - 2)) as ex:
        for i, ((kind, name, log, st), fs) in enumerate(zip(todo, ex.map(judge, [t[2] for t in todo], chunksize=4))):
            done[name] = book[name] = dict(kind=kind, stamp=st, at=os.path.getmtime(log), faults=fs)
            if (i + 1) % 100 == 0:
                print(f"  {i + 1} of {len(todo)}", flush=True)
                json.dump(book, open(OUT, "w"))
    json.dump(book, open(OUT, "w"))

    if one:
        for tool, g, when, what, ev in done.get(one, {}).get("faults", []):
            print(f"  [{tool:8} {g:9}] {when:>6}  {what}: {ev}")
        print("FAIL" if done.get(one, {}).get("faults") else "PASS" if one in done else "no such finished game")
        return
    if gate:
        hit = sorted(((g["at"], n, f) for n, g in done.items() for f in g["faults"] if f[1] == gate), reverse=True)
        for at, n, f in hit:
            print(f"  {n:24} {f[2]:>6}  {f[3]}: {f[4]}")
        print(f"{len({n for _, n, _ in hit})} of {len(done)} games fail {gate}")
        return
    # per gate: games failing it, by kind; the first and the latest game failing it
    per = {}
    for n, g in done.items():
        for tool, gt, when, what, ev in g["faults"]:
            k = (tool, gt)
            e = per.setdefault(k, {"real": set(), "sim": set(), "latest": (0, "")})
            e[g["kind"]].add(n)
            if g["at"] > e["latest"][0]:
                e["latest"] = (g["at"], f"{n} {when} {what}")
    n_real = sum(g["kind"] == "real" for g in done.values())
    n_sim = len(done) - n_real
    print(f"\n{'tool':8} {'gate':12} {'real':>11} {'in memory':>11}  latest failing game")
    for (tool, gt), e in sorted(per.items(), key=lambda kv: -(len(kv[1]["real"]) + len(kv[1]["sim"]))):
        print(f"{tool:8} {gt:12} {len(e['real']):5}/{n_real:<5} {len(e['sim']):5}/{n_sim:<5}  {e['latest'][1][:110]}")
    # the summary the live page reads (tools/live.py, the Gates card and /api/view/gates): per gate the games failing it,
    # real and in memory, and the latest; written only from a run over every game (a --real or --sim run would halve it)
    if want == {"real", "sim"}:
        import issue_gates
        every = {("stop", g) for g in stop_gates.GATES} | {("issue", v[0]) for v in issue_gates.ISSUES.values()} | set(per)
        sm = {"at": time.time(), "n_real": n_real, "n_sim": n_sim,
              "gates": [{"tool": t, "gate": gt, "real": len(per.get((t, gt), {}).get("real", ())),
                         "sim": len(per.get((t, gt), {}).get("sim", ())),
                         "latest": per.get((t, gt), {}).get("latest", (0, ""))[1][:160]} for t, gt in sorted(every)]}
        json.dump(sm, open(SUM + ".tmp", "w"))
        os.replace(SUM + ".tmp", SUM)
    never = [g for g in stop_gates.GATES if ("stop", g) not in per]
    print(f"\nstop gates that never fired on any of {len(done)} games: {', '.join(never) or 'none'}")
    clean = [n for n, g in done.items() if not g["faults"]]
    print(f"games passing every gate: {len(clean)} of {len(done)}" + (f" ({', '.join(sorted(clean)[:10])})" if clean else ""))


if __name__ == "__main__":
    main()

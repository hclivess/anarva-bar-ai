"""The economy model, part by part, against the engine at the same frame.

sim_check plays each logged `[ANV-SIM]` state 30 s forward and sets the stores against the truth; its error mixes the
model's rules with what the model was never given (the jobs begun later, the losses). This splits it: at every logged
state, each part the model starts from is set against the engine's own measure at that frame (the deep capture's
`d_res`, every second):

- income: the model's `make=`, the extractors' metal (`upkept=`) at the share of their upkeep energy covers, against
  the engine's income;
- draw: what the model's flows want (`now flows=`, plus upkeep, plus the converters) against the engine's pull, the
  resources asked for before any stall; and without the converters, against the pull less the gadget's own `mmUse`;
- converters: the model's rate against the gadget's `mmUse` (team rules, logged on change).

A part that is off here is wrong from the first second of every forecast, whatever comes after. Owner, 2026-12-02:
"keep on improving the sim until it matches the game 1:1".

    python -I tools/sim_parts.py rs262 [--log decide_output.txt] [--worst 8]

`--log` reads the states from a decide replay of the same game (today's code); the truth stays the game's.
"""
import argparse
import os
import re
import sqlite3

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FPS = 30  # engine fact
NUM = r"(-?[\d.]+|inf|NaN)"
SIM = re.compile(r"\[ANV-SIM\] f=(\d+) m=" + NUM + "/" + NUM + " e=" + NUM + "/" + NUM + " make=" + NUM + "/" + NUM +
                 " upkeep=" + NUM + r"(?: upkept=" + NUM + ")? conv=" + NUM + "/" + NUM + r" level=" + NUM + r".*?\| now flows=" + NUM + "/" + NUM)


def clock(f):
    return f"{f // FPS // 60}:{f // FPS % 60:02d}"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--log")
    ap.add_argument("--team", type=int, default=0)
    ap.add_argument("--worst", type=int, default=6)
    a = ap.parse_args()
    run = a.run.rstrip("/").split("/")[-1]
    db = sqlite3.connect(os.path.join(ROOT, "runs", "replays_deep.db"))
    res = {r[0]: r[1:] for r in db.execute(
        "select f,m_cur,m_pull,m_inc,m_exp,e_cur,e_pull,e_inc,e_exp from d_res where replay_id=? and team=?",
        (f"ours-{run}", a.team))}
    if not res:
        print(f"{run}: no deep capture - run: python -I tools/game_view.py capture {run}")
        return
    mm = {}
    for f, kv in db.execute("select f,kv from d_teamrules where replay_id=? and team=?", (f"ours-{run}", a.team)):
        v = re.search(r"(?:^| )mmUse=([\d.]+)", kv)
        if v:
            mm[f] = float(v.group(1))
    mm_f = sorted(mm)
    log = a.log or os.path.join(ROOT, "runs", run, "g00", "infolog.txt")
    rows = []
    for line in open(log, encoding="utf-8", errors="replace"):
        m = SIM.search(line)
        if not m:
            continue
        f = int(m.group(1))
        v = [float(x) if x is not None else float("nan") for x in m.groups()[1:]]
        r = res.get(f)
        if r is None:
            continue
        _m, _ms, e, es, mk_m, mk_e, up, upkept, conv_e, conv_mpe, level, fm, fe = v
        upkept = 0.0 if upkept != upkept else upkept
        # the extractors' metal is paid only at the share of their upkeep energy covers, as sim.rs's step does
        # (`m_make - m_upkept * (1 - pace_e)`; Recoil CUnit::SlowUpdate: no upkeep, no extraction)
        need = fe + up
        pace_e = min(1.0, (e + mk_e) / need) if need > 0 else 1.0
        mk_m -= upkept * (1.0 - pace_e)
        # the converters: the gadget's own measure of what they take (team rules `mmUse`) against the model's
        # the team rules are logged on change: the value in force is the last one at or before the frame
        use = next((mm[k] for k in reversed(mm_f) if k <= f), None) if mm_f else None
        # BAR's gadget (luarules/gadgets/game_energy_conversion.lua) takes, every 15 frames, the stock above the level, at
        # most half a second of capacity, and sets it as the converters' upkeep for the next half second: a rate of
        # min(capacity, 2 x excess), paid like any upkeep, so inside the engine's pull
        conv = min(conv_e, 2.0 * max(0.0, e - level * es)) if conv_e > 0 else 0.0
        rows.append({"f": f, "inc_m": (mk_m, r[2]), "inc_e": (mk_e, r[6]), "pull_m": (fm, r[1]),
                     "pull_e": (fe + up + conv, r[5]), "pull_e_nc": (fe + up, r[5] - (use or 0.0)),
                     "conv": (conv, use if use is not None else conv)})
    if not rows:
        print("no [ANV-SIM] state at a captured frame")
        return
    print(f"{run}: {len(rows)} states, the model's parts against the engine at the same frame")
    print(f"{'part':22s} {'mean|err|':>9} {'bias':>8} {'truth':>8} {'share':>6}")
    for k, name in (("inc_m", "metal income"), ("inc_e", "energy income"), ("pull_m", "metal draw vs pull"),
                    ("pull_e", "energy draw vs pull"), ("pull_e_nc", "  vs pull less conv"),
                    ("conv", "converters vs mmUse")):
        d = [x[k][0] - x[k][1] for x in rows]
        t = sum(x[k][1] for x in rows) / len(rows)
        mod = sum(x[k][0] for x in rows) / len(rows)
        print(f"{name:22s} {sum(map(abs, d)) / len(d):9.2f} {sum(d) / len(d):+8.2f} {t:8.1f} "
              f"{mod / t if t else 0:6.2f}")
    for k, name in (("pull_m", "metal draw"), ("pull_e", "energy draw")):
        w = sorted(rows, key=lambda x: -abs(x[k][0] - x[k][1]))[:a.worst]
        print(f"worst {name}: " + "  ".join(f"{clock(x['f'])} {x[k][0]:.1f}/{x[k][1]:.1f}" for x in w))


main()

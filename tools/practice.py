"""A version's practice games, played one after another and scored against a version before it.

Owner, 2026-12-31: "rework all remaining manual tasks to tools". Each version had its own shell script, copied and edited by hand.

24 1v1s (three tapes, one a faction, seeds 1-8, 15 min) and five 4v4s on Salt Reef (seeds 1-5, 20 min) against BARb hard_aggressive at
+0 %, the same seeds for every version. A game that is finished is not played again, so a stopped series goes on where it stopped.
All of them at once, a core each (owner, 2027-01-01), and none while a real game runs, whose speed is judged.

    python -I -X utf8 tools/practice.py <version> --build            (the code as it stands here, kept as runs/sim/bin/play_<version>.exe)
    python -I -X utf8 tools/practice.py <version> --base fr --teams-base hit [--only 1v1|4v4|late] [--seeds 1,2]
"""
from concurrent.futures import ThreadPoolExecutor
import argparse
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SIM = os.path.join(ROOT, "runs", "sim")
BARB = os.path.join(SIM, "barb_det_root", "recoil_2026.09.03", "AI", "Skirmish", "BARb", "stable").replace("\\", "/")
LOW = 0x40  # idle priority: the owner's PC stays usable


def games(version, only=None, seeds=()):
    """Every practice game of a version: (its folder, the tape played on, further arguments)."""
    out = []
    if only == "late":  # what a change does to tier 2 and 3 comes after the 20 minutes the others play (owner: "why are you not priorizing t3 in lategame?")
        out += [(f"el_{version}_{s}", 254, ["--teams", "8", "--minutes", "38"], s) for s in range(1, 5)]
        only = "none"
    if only not in ("4v4", "none"):
        out += [(f"tn_{tp}_{version}_{s}", tp, ["--minutes", "15"], s) for s in range(1, 9) for tp in (251, 243, 187)]
    if only not in ("1v1", "none"):
        out += [(f"es_{version}_{s}", 254, ["--teams", "8", "--minutes", "20"], s) for s in sorted({*range(1, 6), *seeds})]
    return [(d, f"runs/v1a{tp}/g00/tape_0.txt", a + ["--seed", str(s), "--barb-seed", str(s)]) for d, tp, a, s in out]


def finished(log, minutes):
    """Whether a game's log reaches its result or its last minute."""
    last = re.findall(r"\[HARNESS\] stats f=(\d+)", log)
    return "[HARNESS] RESULT" in log or bool(last) and int(last[-1]) >= (minutes - 1) * 1800


def busy(version):
    """What runs already and mustn't be played beside: a real game. Practice games are played side by side, a core each (owner, 2027-01-01:
    "idk cpu is at 9%", and "yes" to all of a version's at once; "only 1 by 1" before), but
    not the same version's twice: start 3 of `qh` was played by two runs at once into one folder"""
    t = subprocess.run(["tasklist", "/NH"], capture_output=True, text=True, errors="replace").stdout
    return sorted(set(re.findall(rf"^(spring-headless\.exe|play_{re.escape(version)}\.exe)", t, re.M)))


def whose_fault(code, err):
    """What a game that broke off died of, from its error output: the line naming the module (`hosted AI` is BARb's library, not ours) or
    our own panic; nothing for a game that ended well. Thrown away until es_gy_2 broke off at 13:15 and had to be played again to know"""
    if not code:
        return ""
    return next((x[:160] for x in err.splitlines() if x.startswith("FAULT 0x") or "panicked" in x), "no reason given")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("version")
    ap.add_argument("--build", action="store_true")
    ap.add_argument("--base")
    ap.add_argument("--teams-base")
    ap.add_argument("--only", choices=("1v1", "4v4", "late"), help="late: four 4v4s of 38 minutes, played only when asked for")
    ap.add_argument("--seeds", help="only these, as 1,2: two versions turn about, so a long series tells something before its end")
    a = ap.parse_args()
    exe = os.path.join(SIM, "bin", f"play_{a.version}.exe")
    if a.build:
        subprocess.run(["cargo", "build", "-q", "--profile", "quick", "--example", "play", "--example", "decide", "-j", "8"],
                       cwd=os.path.join(ROOT, "core-rs"), check=True)
        os.makedirs(os.path.dirname(exe), exist_ok=True)
        for k in ("play", "decide"):
            shutil.copy2(os.path.join(ROOT, "core-rs", "target", "quick", "examples", k + ".exe"), exe.replace("play_", k + "_"))
        print("built", exe, flush=True)
    if (a.only or a.seeds) and not a.base and not a.teams_base:
        sys.exit("nothing played: name the version to compare with (--base for 1v1s, --teams-base for 4v4s)")
    if not a.base and not a.teams_base:
        return
    if not os.path.exists(exe):
        sys.exit(f"no {exe}: --build first")
    todo = []
    for d, tape, args in games(a.version, a.only, [int(s) for s in (a.seeds or "").split(",") if s]):
        if a.seeds and args[args.index("--seed") + 1] not in a.seeds.split(","):
            continue
        log = os.path.join(SIM, d, "g00", "infolog.txt")
        minutes = int(args[args.index("--minutes") + 1])
        if os.path.exists(log) and finished(open(log, encoding="utf8", errors="replace").read(), minutes):
            continue
        todo.append((d, tape, args))
    b = busy(a.version)
    if todo and b:
        sys.exit("not played beside " + ", ".join(b) + "; run it again after")

    def play(game):
        d, tape, args = game
        r = subprocess.run([exe, tape, os.path.join("runs", "sim", d), "--bonus", "0", "--barb", BARB, "--barb-profile", "hard_aggressive", *args],
                           cwd=ROOT, creationflags=LOW, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, errors="replace")
        print(d, "exit", r.returncode, whose_fault(r.returncode, r.stderr), flush=True)
    # half the cores, so that the PC stays usable
    with ThreadPoolExecutor(max(1, (os.cpu_count() or 2) // 2)) as pool:
        list(pool.map(play, todo))
    tn = lambda v: ",".join(f"sim/tn_{tp}_{v}_" for tp in (251, 243, 187))
    for only, base, of in (("1v1", a.base, tn), ("4v4", a.teams_base, lambda v: f"sim/es_{v}_"), ("late", a.teams_base, lambda v: f"sim/el_{v}_")):
        if base and (a.only == only or a.only is None and only != "late"):
            print("==", only, flush=True)
            subprocess.run([sys.executable, "-I", "-X", "utf8", "tools/score.py", f"{base}={of(base)}", f"{a.version}={of(a.version)}"], cwd=ROOT)


if __name__ == "__main__":
    main()

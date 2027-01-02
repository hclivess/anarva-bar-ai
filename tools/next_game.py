"""The next real game against BARb hard_aggressive, chosen, installed, played and entered by itself.

Owner, 2026-12-31: "rework all remaining manual tasks to tools". Until then each game had a script edited by hand (tag, map, sides).

From the table of played games (docs/wiki/real-games.md): the tag after the last, the other format (owner: "in both 4v4 and 1v1
(rotate it)"), our faction and the map longest not played in it, the enemy faction longest not met. It starts only
- from committed, pushed code that differs from the last game's (owner: "fix the game between runs"),
- with no other real game running and BAR not holding the installed AI,
- once the last game has its spectator's report and is in the table.
Then: install (tools/install.ps1 -Latest, tools/e2e.py), tools/swing.py to the end, the result's row in the table, and our base and
habits beside the winners'.

    python -I -X utf8 tools/next_game.py --dry          (what it would play, and what stands in the way)
    python -I -X utf8 tools/next_game.py [--map M] [--we F] [--they F] [--format 4v4]
    python -I -X utf8 tools/next_game.py --enter v1a260 (a game played already: its row)
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TABLE = os.path.join(ROOT, "docs", "wiki", "real-games.md")
DLL = "C:/Hry/Beyond-All-Reason/data/AI/Skirmish/Anarva/stable/SkirmishAI.dll"
FACTIONS = ("Armada", "Cortex", "Legion")
# the maps played by format, with the start boxes of a team game (none: the map's own start places)
MAPS = {
    "4v4": {"Salt Reef 1.1": "0,0.2,0,1;0.8,1,0,1", "Angel Crossing 1.5.1": "0,1,0,0.34;0,1,0.8,1",
            "Pinewood_Derby_V1": "0,0.2,0,1;0.8,1,0,1", "Comet Catcher Remake 1.8": "0,0.25,0,0.25;0.75,1,0.75,1"},
    "1v1": {"Hooked 1.1.1": None, "Forge v2.3": None},
}


def plain(name):
    return name.replace("_", " ").strip().lower()


def rows(text):
    """The table's games, oldest first: run, code, map, format, we, barb, bonus, result, at."""
    out = []
    for l in text.splitlines():
        c = [x.strip() for x in l.strip().strip("|").split("|")]
        if l.startswith("| v1a") and len(c) == 9:
            out.append(dict(zip(("run", "code", "map", "format", "we", "barb", "bonus", "result", "at"), c)))
    return out


def longest_ago(names, played):
    """Of `names` the one not played for longest (`played`: oldest first); never played comes first, equals in their order."""
    last = {plain(p): i for i, p in enumerate(played)}
    return min(names, key=lambda n: last.get(plain(n), -1))


def choose(games, fmt=None, mp=None, we=None, they=None):
    """The next game from those played."""
    last = games[-1]
    fmt = fmt or ("1v1" if last["format"] == "4v4" else "4v4")
    we = we or longest_ago(FACTIONS, [g["we"] for g in games])
    they = they or longest_ago([f for f in FACTIONS if f != we], [g["barb"] for g in games])
    mp = mp or longest_ago(MAPS[fmt], [g["map"] for g in games if g["format"] == fmt])
    tag = "v1a%d" % (max(int(g["run"][3:]) for g in games) + 1)
    return {"run": tag, "format": fmt, "map": mp, "we": we, "they": they}


def in_the_way(dirty, pushed, code, last_code, playing, held, reported):
    """Why no game may start now, all reasons."""
    out = []
    if dirty:
        out.append("not committed: " + ", ".join(dirty))
    if not pushed:
        out.append("the commit is not on origin/main")
    if not code:
        out.append(f"the AI's code is the last game's ({last_code}): no new fix to play")
    if playing:
        out.append("a real game is running")
    if held:
        out.append("BAR holds the installed AI")
    if not reported:
        out.append("the last game has no spectator's report")
    return out


def row(run, script, code, log):
    """A game's row of the table, from its own record; None while it has no result."""
    won = re.findall(r"\[f=(\d+)\][^\n]*\[HARNESS\] RESULT winners=(\d+)", log)
    if not won:
        return None
    f, w = won[-1]
    at = int(f) // 30
    mp = re.search(r"mapname\s*=\s*([^;\n]+);", script, re.I)[1].strip()
    side = {int(t): s.strip().capitalize() for t, s in re.findall(r"\[team(\d+)\]\s*\{[^}]*?side\s*=\s*([^;\n]+);", script, re.I)}
    ally = {int(t): int(a) for t, a in re.findall(r"\[team(\d+)\]\s*\{[^}]*?allyteam\s*=\s*(\d+)\s*;", script, re.I)}
    n = [sum(a == k for a in ally.values()) for k in (0, 1)]
    bonus = re.findall(r"(?:incomemultiplier|handicap)\s*=\s*([\d.]+)", script, re.I)
    bonus = max((float(b) - 1) * 100 if float(b) < 10 and float(b) >= 1 else float(b) for b in bonus) if bonus else 0
    foe = next(t for t, a in sorted(ally.items()) if a == 1)
    return f"| {run} | {code[:7]} | {mp.replace('_', ' ')} | {n[0]}v{n[1]} | {side[0]} | {side[foe]} | +{bonus:.0f} % | {'won' if w == '0' else 'lost'} | {at // 60}:{at % 60:02d} |"


def entered(text, line):
    """The table with the game's row at its end, once, and its title brought up to it."""
    run = line.split("|")[1].strip()
    keep = [l for l in text.rstrip("\n").split("\n") if not l.startswith(f"| {run} |")]
    keep[0] = re.sub(r"to v1a\d+", "to " + run, keep[0])
    return "\n".join(keep + [line]) + "\n"


def git(*a, cwd=ROOT):
    return subprocess.run(["git", *a], cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def tasks(*a):
    return subprocess.run(["tasklist", "/NH", *a], capture_output=True, text=True, errors="replace").stdout


def enter(run):
    d = os.path.join(ROOT, "runs", run)
    read = lambda *p: open(os.path.join(d, *p), encoding="utf8", errors="replace").read()
    line = row(run, read("g00", "script.txt"), json.loads(read("code.json"))["commit"], read("g00", "infolog.txt"))
    if not line:
        sys.exit(f"{run} has no result")
    text = open(TABLE, encoding="utf8").read()
    with open(TABLE, "w", encoding="utf8") as f:
        f.write(entered(text, line))
    print(line, flush=True)
    # the Academy learns from the game (owner, 2027-01-02: "turn academy into a tool"); a fault there never holds up the next game
    got = subprocess.run([sys.executable, "-P", "-X", "utf8", os.path.join(ROOT, "tools", "academy.py"), "refresh"], cwd=ROOT, capture_output=True, text=True, encoding="utf8")
    print(got.stdout.strip() if got.returncode == 0 else f"the Academy did not read it: {got.stderr.strip()[-300:]}", flush=True)


def install(real, run):
    """Builds main in the games' own checkout, backs the installed AI up, installs and checks it (e2e)."""
    git("checkout", "-q", "--detach", "main", cwd=real)
    git("checkout", "-q", "--", ".", cwd=real)
    target = os.path.join(ROOT, "core-rs", "target", "ag_quick")
    env = {**os.environ, "CARGO_TARGET_DIR": target, "PYTHONUTF8": "1"}
    subprocess.run(["cargo", "build", "-q", "--profile", "quick", "-j", "12"], cwd=os.path.join(real, "core-rs"), env=env, check=True)
    old = os.path.join(ROOT, "runs", "installed_before_" + run)
    os.makedirs(old, exist_ok=True)
    if not os.path.exists(os.path.join(old, "SkirmishAI.dll")):
        shutil.copy2(DLL, old)
    built = os.path.join(target, "quick", "SkirmishAI.dll")
    subprocess.run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", os.path.join(real, "tools", "install.ps1"),
                    "-Latest", "-Dll", built], env=env, check=True)
    if open(DLL, "rb").read() != open(built, "rb").read():
        sys.exit("INSTALL FAILED: the installed AI is not the one built")
    out = subprocess.run([sys.executable, "-I", "tools/e2e.py", f"runs/e2e_{run}", "--core", os.path.join(real, "core-rs")],
                         cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf8", errors="replace").stdout
    print(out[-600:], flush=True)
    if not re.search(r"PASS: (10|9) of 10", out):
        sys.exit("INSTALL FAILED: e2e")


def swing_cmd(g):
    """The game's own command. What follows a game (the checklist, the deep capture, every per-game tool) is never left out: `--no-post` stood here
    from 2026-12-31 on, untold, and no game kept its deep capture or its tools' output (owner, 2027-01-02: "deep capture dropped? why :'(((")"""
    n = g["format"][0]
    return [sys.executable, "-I", "tools/swing.py", os.path.join(ROOT, "runs", g["run"]).replace("\\", "/"), "--map", g["map"],
            "--side0", g["we"], "--side1", g["they"], "--n0", n, "--n1", n]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dry", action="store_true")
    ap.add_argument("--enter")
    ap.add_argument("--format", choices=MAPS)
    ap.add_argument("--map")
    ap.add_argument("--we", choices=FACTIONS)
    ap.add_argument("--they", choices=FACTIONS)
    ap.add_argument("--asked", action="store_true", help="the owner asked for a game: the installed version plays again, with no new fix")
    a = ap.parse_args()
    if a.enter:
        return enter(a.enter)
    games = rows(open(TABLE, encoding="utf8").read())
    g, last = choose(games, a.format, a.map, a.we, a.they), games[-1]
    print("next:", ", ".join(f"{k} {v}" for k, v in g.items()), flush=True)
    git("fetch", "-q")
    new = git("diff", "--name-only", last["code"], "HEAD", "--", "core-rs/src")
    no = in_the_way([l[3:] for l in git("status", "--porcelain", "-uno").splitlines()],
                    git("rev-parse", "HEAD") == git("rev-parse", "origin/main"),
                    new or a.asked, last["code"],
                    "spring-headless" in tasks("/FI", "IMAGENAME eq spring-headless.exe"),
                    "spring" in tasks("/M", "SkirmishAI.dll").lower(),
                    os.path.exists(os.path.join(ROOT, "docs", "spectator", last["run"] + ".md")))
    for x in no:
        print("in the way:", x)
    if a.dry or no:
        sys.exit(1 if no else 0)
    real = next((l.split()[0] for l in git("worktree", "list").splitlines() if l.split()[0].endswith("/bar_real")), None)
    if not real:
        sys.exit("no checkout for real games (a worktree named bar_real)")
    if new:
        install(real, g["run"])
    cmd = swing_cmd(g)
    boxes = MAPS[g["format"]].get(g["map"])
    with open(os.path.join(ROOT, "runs", g["run"] + "_swing.txt"), "w") as f:
        subprocess.run(cmd + (["--boxes", boxes] if boxes else []), cwd=real, stdout=f, stderr=f)
    enter(g["run"])
    for t in ("bases.py", "habits.py"):
        subprocess.run([sys.executable, "-P", "-X", "utf8", os.path.join("tools", t), "runs/" + g["run"]], cwd=ROOT)


if __name__ == "__main__":
    main()

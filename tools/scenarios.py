"""Practice against the cheeses players use most: a scripted opponent in memory (`examples/play.rs --recorded`).

Owner, 2026-12-21: "create a test scenario where the enemy just swarms you with pawns from the beginning raiding your
base - you are very succeptible to losing that" / "create a file scenarios.py where we will practice the most commonly
played cheese".

Which cheeses, from the replays (`runs/replays.db`, 110 1v1s, 218 player-games; armed mobile units built before 6:00):
one cheap raider massed from a lab begun at once is the most common opening by far. A player-game is counted when
one kind is >= 8 units and >= 60% of the early army:
- grunts (Grunt, corak, Bot Lab): 65 player-games, 27 won; lab at 1:00, first unit 1:48, 27 by 6:00 (max 59);
- incisors (Incisor, corgator, Vehicle Plant): 33, 18 won; lab 1:12, first 2:54, 11 by 6:00;
- pawns (Pawn, armpw, Bot Lab): 28, 16 won; lab 1:00, first 2:18, 22 by 6:00;
- blitzes (Blitz, armflash, Vehicle Plant): 23, 12 won; lab 1:06, first 3:00, 14 by 6:00.
(Armed air before 5:00 came in 12 player-games, too few for a scenario yet.)

And one in the real engine, as memory plays air badly: `air`, 250 fighters and 60 bombers that fly runs at our dearest buildings (owner, 2027-01-02: "i want
you to add a third scenario: 250 fighters + 60 bomber runs. you are supposed to defend against that"). A 4v4 v BARb hard_aggressive with a fifth seat on
their side whose planes come evenly from 20:00 to 30:00, where a scout can see them, and fly a run every 120 s until no bomber is left
(tools/air_raid). Theirs are Cortex's second tier by default: some 55,000 metal.
And `nukes` on the same seat (owner, 2027-01-02: "another scenario is 8 nuclear silos fully charged"): 8 silos put up one by one from 20:00 to 30:00, all full at
30:00 (10 missiles each), then a salvo of all every 30 s, each at the place where its blast takes the most of ours.

The opponent's play, as those players open: the commander takes its nearest extractors, begins the lab, puts down
solars, then helps the lab. The lab makes only the raider, rallied into our base. Every living raider is sent on to the
next of our buildings in turn every 10 s, so the swarm sweeps our extractors as a raiding player does. Build places are
the ones BARb itself used on the map in a memory game of the same tape (`--from`), so every one is a legal place.

Usage:
  python -I tools/scenarios.py list
  python -I tools/scenarios.py make <cheese> [--tape T] [--from SIM_RUN]   writes runs/scenarios/<cheese>/
  python -I tools/scenarios.py run <cheese> --exe PLAY_EXE [--seeds 0-3] [--minutes 20]
  python -I tools/scenarios.py report <cheese>                              each seed: result, what the swarm took
  python -I tools/scenarios.py air runs/<name> [--we Armada] [--they Cortex] [--map M] [--air 250,60,20,30,120] [--minutes 44]   play it, then tell it
  python -I tools/scenarios.py nukes runs/<name> [--we ...] [--nukes 8,20,30,30]   the same with silos
  python -I tools/scenarios.py snipers runs/<name> [--we ...] [--snipers 20,15,180]   20 Sharpshooters from 15:00, whole again every 3 minutes (owner, 2027-01-02)
  python -I tools/scenarios.py hills runs/<name> [--we ...] [--hills 6,3,20,180]      6 Fatboys and 3 Vanguards on hilltops we don't see, from 20:00 (owner, 2027-01-02)
  python -I tools/scenarios.py ridge runs/<name> [--we ...] [--ridge 4,4,3,2,2,2,20,180]   4 Arbiters, 4 Ambassadors, 3 Negotiators, 2 Catapults, 2 Catalysts and 2 Paralyzers behind a ridge we can't
                                                                      walk over, on Angel Crossing, from 20:00 (owner, 2027-01-02)
  python -I tools/scenarios.py air-report runs/<name>                       each run: who flew, what we shot down with what, what we lost
"""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TAPE = ROOT / "runs" / "v1a68" / "g00" / "tape_0.txt"
FROM = ROOT / "runs" / "sim" / "kd_0"

# side, commander, lab, raider, extractor, solar
CHEESES = {
    "grunts": ("Cortex", "corcom", "corlab", "corak", "cormex", "corsolar"),
    "incisors": ("Cortex", "corcom", "corvp", "corgator", "cormex", "corsolar"),
    "pawns": ("Armada", "armcom", "armlab", "armpw", "armmex", "armsolar"),
    "blitzes": ("Armada", "armcom", "armvp", "armflash", "armmex", "armsolar"),
}
SHIFT = 32
WAVE = 300  # frames between the swarm's sends (10 s)
LAB_EVERY = 150  # frames between the lab's added raider (the queue only grows: the lab never stands)


def places(truth):
    """Team 1's early build places by kind class, team 0's buildings in birth order, and both starts."""
    mex, solar, lab, ours, start = [], [], [], [], {}
    for line in truth.read_text(errors="replace").splitlines():
        w = line.split()
        if not w or w[0] != "born" or len(w) < 7:
            continue
        f, team, kind, x, z = int(w[1]), int(w[2]), w[4], float(w[5]), float(w[6])
        if kind.endswith("com") and f < 0:
            start[team] = (x, z)
        elif team == 1 and f < 9000:
            p = (x, z)
            if kind.endswith("mex") and p not in mex:
                mex.append(p)
            elif kind.endswith(("solar", "win")) and p not in solar:
                solar.append(p)
            elif kind.endswith(("lab", "vp")) and p not in lab:
                lab.append(p)
        elif team == 0 and f < 18000 and kind.endswith(("mex", "solar", "win", "lab", "vp", "rad")):
            ours.append((x, z))
    return mex, solar, lab, ours, start


def make(cheese, tape, run_from):
    side, com, lab, raider, mexk, solk = CHEESES[cheese]
    mex, solar, labs, ours, start = places(Path(run_from) / "g00" / "truth.txt")
    (sx, sz), home = start[1], start[0]
    d2 = lambda p: (p[0] - sx) ** 2 + (p[1] - sz) ** 2
    mex.sort(key=d2)
    solar.sort(key=d2)
    targets = ours or [home]
    lines = [f"start 1 {com} {sx:.0f} {sz:.0f}"]
    # the commander: two extractors, the lab, three solars, two more extractors, then three solars; then it helps the lab
    queue = [(mexk, mex[0]), (mexk, mex[1]), (lab, labs[0]), (solk, solar[0]), (solk, solar[1]), (solk, solar[2]),
             (mexk, mex[2]), (mexk, mex[3]), (solk, solar[3]), (solk, solar[4]), (solk, solar[5])]
    for i, (k, (x, z)) in enumerate(queue):
        lines.append(f"6 1 {com} 0 build {SHIFT if i else 0} {k} {x:.0f} {z:.0f} 0")
    lines.append(f"2400 1 {com} 0 guard {SHIFT} 1 {lab} 0")
    # the lab: a raider added every LAB_EVERY frames, rallied into our base (an order to a lab not yet built is dropped)
    for f in range(600, 36 * 1800, LAB_EVERY):
        lines.append(f"{f} 1 {lab} 0 build 0 {raider}")
        lines.append(f"{f} 1 {lab} 0 fight 0 {home[0]:.0f} {home[1]:.0f}")
    # the swarm: every living raider to the next of our buildings, wave after wave (orders to the dead are dropped)
    for k, f in enumerate(range(3000, 36 * 1800, WAVE)):
        x, z = targets[k % len(targets)]
        for n in range(0, 2 + f // LAB_EVERY // 2):
            lines.append(f"{f} 1 {raider} {n} fight 0 {x:.0f} {z:.0f}")
    out = ROOT / "runs" / "scenarios" / cheese
    out.mkdir(parents=True, exist_ok=True)
    (out / "orders.txt").write_text("\n".join(lines) + "\n")
    # the tape with their side as the cheese's (an Armada swarm needs an Armada commander and lab)
    t = Path(tape).read_text(encoding="utf-8", errors="replace")
    a = t.index("[team1]")
    b = t.index("side=", a)
    e = t.index(";", b)
    t = t[:b] + f"side={side}" + t[e:]
    (out / "tape_0.txt").write_text(t, encoding="utf-8")
    script = Path(tape).with_name("script.txt")
    if script.exists():
        s = script.read_text(encoding="utf-8", errors="replace")
        a = s.find("[team1]")
        if a >= 0:
            b = s.index("side=", a)
            s = s[:b] + f"side={side}" + s[s.index(";", b):]
        (out / "script.txt").write_text(s, encoding="utf-8")
    print(f"{cheese}: {len(lines) - 1} orders, {side} from ({sx:.0f},{sz:.0f}) into {len(targets)} of our places -> {out}")
    return out


def seeds(spec):
    a, _, b = spec.partition("-")
    return list(range(int(a), int(b or a) + 1))


def run(cheese, exe, spec, minutes):
    out = ROOT / "runs" / "scenarios" / cheese
    if not (out / "orders.txt").exists():
        make(cheese, TAPE, FROM)
    procs = []
    for s in seeds(spec):
        dst = ROOT / "runs" / "sim" / f"sc_{cheese}_{s}"
        log = open(f"{dst}.out", "w")
        procs.append(subprocess.Popen([exe, str(out / "tape_0.txt"), str(dst), "--teams", "2", "--minutes", str(minutes),
                                       "--seed", str(s + 1), "--recorded", str(out / "orders.txt")],
                                      stdout=log, stderr=subprocess.STDOUT, cwd=ROOT / "core-rs"))
    for p in procs:
        p.wait()
    report(cheese, spec)


def report(cheese, spec):
    raider = CHEESES[cheese][3]
    for s in seeds(spec):
        g = ROOT / "runs" / "sim" / f"sc_{cheese}_{s}"
        o = Path(f"{g}.out")
        over = next((l for l in o.read_text(errors="replace").splitlines() if "game over" in l), "no end") if o.exists() else "not run"
        lost = {}
        killed = born = 0
        tr = g / "g00" / "truth.txt"
        for line in (tr.read_text(errors="replace").splitlines() if tr.exists() else []):
            w = line.split()
            if w and w[0] == "born" and w[2] == "1" and w[4] == raider:
                born += 1
            if w and w[0] == "dead" and len(w) >= 10:
                m = int(w[1]) // 1800
                if w[2] == "0":
                    lost.setdefault(m, []).append(w[4])
                elif w[4] == raider and w[7] == "0":
                    killed += 1
        by10 = sum(len(v) for k, v in lost.items() if k < 10)
        kinds = {}
        for k, v in lost.items():
            if k < 10:
                for u in v:
                    kinds[u] = kinds.get(u, 0) + 1
        top = ", ".join(f"{u} {n}" for u, n in sorted(kinds.items(), key=lambda x: -x[1])[:6])
        print(f"{cheese} seed {s}: {over.strip()} | their {raider}: {born} made, {killed} killed | ours lost by 10:00: {by10} ({top})")


def air(out, we, they, map_name, spec, minutes, what="air"):
    """Plays the air raid, or the nukes, in the engine with the installed Anarva and tells it."""
    g = Path(out).resolve() / "g00"
    subprocess.run([sys.executable, "-I", "-X", "utf8", str(ROOT / "tools" / "run_match.py"), str(g), "--n0", "4", "--n1", "4", "--side0", we, "--side1", they,
                    "--map", map_name, "--" + what, spec, "--game-minutes", str(minutes), "--minutes", "0", "--tape-teams", "0"], check=False)
    print(air_report(g / "infolog.txt"))


def air_report(log):
    """What the [AIR] lines of a game tell, run by run."""
    runs, order, end = {}, [], ""
    for line in Path(log).read_text(encoding="utf-8", errors="replace").splitlines():
        if "[AIR] " not in line:
            continue
        what, _, rest = line.split("[AIR] ", 1)[1].partition(" ")
        kv = dict(w.split("=", 1) for w in (what + " " + rest).split() if "=" in w)
        if what.startswith(("salvo=", "party=", "hills=", "ridge=")):
            k = kv.get("salvo") or kv.get("party") or kv.get("hills") or kv["ridge"]
            runs[k] = {"go": kv, "lost": {}, "by": {}, "hit": {}, "m": 0}
            order.append(k)
        elif what.startswith("run="):
            runs[kv["run"]] = {"go": kv, "lost": {}, "by": {}, "hit": {}, "m": 0}
            order.append(kv["run"])
        elif what == "over":
            s = int(kv["f"]) // 30
            end = f"no bomber left at {s // 60}:{s % 60:02d}, {kv['fighters']} fighters" if "fighters" in kv else \
                f"their last missile fired by {s // 60}:{s % 60:02d}, {kv['silos']} silos stand"
        elif what in ("lost", "hit"):
            r = runs.setdefault(kv["run"], {"go": {}, "lost": {}, "by": {}, "hit": {}, "m": 0})
            r["lost" if what == "lost" else "hit"][kv["kind"]] = r["lost" if what == "lost" else "hit"].get(kv["kind"], 0) + 1
            if what == "lost":
                r["by"][kv["by"]] = r["by"].get(kv["by"], 0) + 1
            else:
                r["m"] += int(kv["m"])
    top = lambda d, n=5: ", ".join(f"{k} {v}" for k, v in sorted(d.items(), key=lambda x: (-x[1], x[0]))[:n]) or "none"
    rows = []
    if "0" in runs:
        rows.append(f"before the first run: planes lost {top(runs['0']['lost'])}")
    for k in order:
        r, s = runs[k], int(runs[k]["go"]["f"]) // 30
        if "snipers" in r["go"]:
            rows.append(f"party {k} at {s // 60}:{s % 60:02d}: {r['go']['snipers']} Sharpshooters | we killed {r['lost'].get('armsnipe', 0)} (by {top(r['by'])}) | "
                        f"we lost {r['m']} metal: {top(r['hit'])}")
            continue
        if "up" in r["go"]:
            g = r["go"]
            rows.append(f"{'hills' if 'hills' in g else 'ridge'} {k} at {s // 60}:{s % 60:02d}: {g['new']} guns new, still up {g['up'].replace(':', ' ').replace(',', ', ')} | we killed {top(r['lost'], 6)} (by {top(r['by'])}) | "
                        f"we lost {r['m']} metal: {top(r['hit'])}")
            continue
        if "silos" in r["go"]:
            g = r["go"]
            rows.append(f"salvo {k} at {s // 60}:{s % 60:02d}: {g['silos']} silos, {g['loaded']} missiles v our {g['guards']} anti-nukes, {g['stock']} missiles | "
                        f"silos destroyed {sum(r['lost'].values())} | we lost {r['m']} metal: {top(r['hit'])}")
            continue
        rows.append(f"run {k} at {s // 60}:{s % 60:02d}: {r['go']['fighters']} fighters, {r['go']['bombers']} bombers at {r['go']['first']} | shot down {top(r['lost'])} "
                    f"(by {top(r['by'])}) | we lost {r['m']} metal: {top(r['hit'])}")
    rows.append(f"in all we lost {sum(r['m'] for r in runs.values())} metal to them; {end or 'they had more at the end'}")
    return "\n".join(rows)


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("what", choices=["list", "make", "run", "report", "air", "nukes", "snipers", "hills", "ridge", "air-report"])
    ap.add_argument("cheese", nargs="?")
    ap.add_argument("--tape", default=str(TAPE))
    ap.add_argument("--from", dest="run_from", default=str(FROM))
    ap.add_argument("--exe")
    ap.add_argument("--seeds", default="0-3")
    ap.add_argument("--minutes", default="20")
    ap.add_argument("--we", default="Armada")
    ap.add_argument("--they", default="Cortex")
    ap.add_argument("--map", default="")
    ap.add_argument("--air", default="250,60,20,30,120")
    ap.add_argument("--nukes", default="8,20,30,30")
    ap.add_argument("--snipers", default="20,15,180")
    ap.add_argument("--hills", default="6,3,20,180")
    ap.add_argument("--ridge", default="4,4,3,2,2,2,20,180")
    a = ap.parse_args(argv)
    if a.what in ("air", "nukes", "snipers", "hills", "ridge", "air-report"):
        if not a.cheese:
            ap.error("air needs the game's folder, as runs/air1")
        if a.what != "air-report":
            air(a.cheese, a.we, a.they, a.map or ("Angel Crossing 1.5.1" if a.what == "ridge" else "Salt Reef 1.1"), getattr(a, a.what), {"snipers": 30, "hills": 35, "ridge": 35}.get(a.what, 44) if a.minutes == "20" else a.minutes, a.what)
        else:
            print(air_report(Path(a.cheese) / "g00" / "infolog.txt"))
        return 0
    if a.what == "list":
        for k, v in CHEESES.items():
            print(f"{k:9s} {v[0]:7s} {v[2]:7s} -> {v[3]}")
        return 0
    if a.cheese not in CHEESES:
        ap.error(f"cheese: one of {', '.join(CHEESES)}")
    if a.what == "make":
        make(a.cheese, a.tape, a.run_from)
    elif a.what == "run":
        if not a.exe:
            ap.error("run needs --exe (a built examples/play.exe)")
        run(a.cheese, a.exe, a.seeds, a.minutes)
    else:
        report(a.cheese, a.seeds)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

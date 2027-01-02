"""Iterative method (owner, 2026-11-26): "monitor every stat - energy, metal, army, damage taken vs dealt. the moment it
swings to the enemy player, you should resign and rework yourself".

Runs one game (tools/batch.py) and sets our true stats, minute by minute, against the PLAYERS who won 1v1 on the same
map (runs/replays.db; all 1v1 winners when the map has none) - never against BARb (owner, 2026-12-01: "COMPARE YOURSELF
TO PLAYERS NOT TO FUCKING BARB ... YOU WILL ALWAYS DO THAT ... NEVER AGAINST FUCKING BARB"). BARb is only the opponent:
its result is the game's result, nothing more. Marks the first time we are under the players' median on both the economy
(metal income) and the army two minutes running (owner, 2026-11-30: "behind on both"; no share of it: the 0.9 was a
hand-picked constant). After the last minute a winner's game ran, that winner's final state is the yardstick (Hooked's
end at 8.8-10.2 minutes; without it nothing after 10:00 was judged). Prints the moment, our stats against the players,
and our decision lines from the half minute before it - the thing to fix next. The game plays to its end (--stop brings
the stop back, through the harness's LuaUI/STOP, never a kill); the result lists every stat minute by minute, extractors
included, and each one's first fall under the median.

After the game it runs the post-game assessment (postgame): tools/check_game.py (to <out>/check_game.txt), a crash's
frames through tools/symbolize.py, and the deep capture with tools/game_view.py capture + blind (to <out>/blind.txt).

usage: python tools/swing.py runs/<out> [--map "Comet Catcher Remake 1.8"] [--side0 Armada --side1 Cortex] [--minutes 20]
       [--no-capture] [--no-post]
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import time

STAT = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ team=(\d) units=\d+ army_m=(\d+) static_m=(\d+) m_inc=([\d.]+) "
                  r"e_inc=(\d+) m=[\d/]+ e=(\d+)/(\d+) killed_m=(\d+) lost_m=(\d+) dmg_out=(\d+) dmg_in=(\d+)(?: build_m=(\d+))?(?: dmgm_out=(\d+) dmgm_in=(\d+))?")
# stat -> how ours is compared with theirs (bigger is better for all; damage and kills as a share of the exchange)
STATS = ["metal income", "energy short", "army", "buildings", "army+buildings", "damage share", "kill share"]
# stats that stop a game: the owner's list (energy, metal, army, damage taken vs dealt) and the total value. Buildings
# alone are printed, not judged: with income level and army+buildings level (680 vs 686) a lead in army over buildings
# is a split, not being outplayed (swe26 stopped on buildings 460 vs 600 with army 220 vs 86).
JUDGED = [s for s in STATS if s != "buildings"]
# our extractors: the harness's tech line (the stats line has none); the players' come from replays.db stats.mex. rs262 was
# under the winners on extractors from 3:00 to its loss at 28:57 (1 against their 2-4) while its army was over them, so
# the result says each stat's first fall, not only the economy-and-army mark
# mex=T1/T2: both stand as extractors (a Moho replaces the extractor it upgrades; vs104 at 25:00 held 7 + 9 and was
# counted 7)
TECH = re.compile(r"\[HARNESS\] tech f=(\d+) team=(\d) .*?mex=(\d+)/(\d+)")


def values(t):
    f, team, army, static, minc, einc, ecur, esto, killed, lost, dout, din, build, doutm, dinm = t
    build = int(build or 0)
    # damage share in metal where the harness logs it (hp x metal per hp); older logs: hp
    dshare = (int(doutm) / max(1, int(doutm) + int(dinm))) if doutm else int(dout) / max(1, int(dout) + int(din))
    return {
        "energy short": 1.0 if int(ecur) * 10 < int(esto) else 0.0,  # bank under a tenth: production waits
        "metal income": float(minc), "energy income": float(einc), "army": int(army), "buildings": int(static),
        # all we own: constructors too (the harness counted them nowhere: two constructor vehicles, ~240 metal, read as
        # being outplayed at 2:00 with buildings level, swe36)
        "army+buildings": int(army) + int(static) + build,
        "damage share": dshare,
        # metal exchanged (damage, kills), for whether a share is judged at all (main)
        "exchange": max(int(doutm or 0) + int(dinm or 0), int(killed) + int(lost)),
        "kill share": int(killed) / max(1, int(killed) + int(lost)),
    }


def table(ours, pl, inline=False):
    """our stats against the players' at one minute (their median): '<- below' under it, '<- under every winner' under the
    weakest of them too, '<- above' over it"""
    parts = []
    for k in ("metal income", "energy income", "army", "extractors"):
        o = ours.get(k)
        if o is None:
            continue
        t = pl.get(k)
        lo = pl.get(k + " low")
        mark = "" if t is None else ("  <- under every winner" if lo is not None and o < lo else
                                     ("  <- below" if o < t else ("  <- above" if o > t else "")))
        parts.append(f"{k} {o:.1f} vs {'-' if t is None else f'{t:.1f}'}{mark}")
    if inline:
        print("  " + " | ".join(parts) + (f"  (n={pl['n']}" + (f", {pl['held']} as won" if pl.get('held') else "") + ")" if pl else ""))
    else:
        for x in parts:
            print("   " + x)


def players(mapname):
    """the yardstick: per minute, the median of the players who won 1v1 on this map (their games are the conditions we
    play under: Hooked has 6 metal spots and its winners hold 1-3 extractors at 4:00, the all-map median 12); all 1v1
    winners when the library has none on this map. A minute counts while at least one of their games still runs."""
    import sqlite3, statistics
    c = sqlite3.connect(os.path.join("runs", "replays.db")).cursor()
    q = "select t.replay_id,t.team from teams t join replays r on r.id=t.replay_id where t.won=1 and r.file like '1v1/%'"
    ws = c.execute(q + " and r.map=?", (mapname,)).fetchall()
    where = f"on {mapname}"
    if not ws:
        ws, where = c.execute(q).fetchall(), "on every map (none on " + mapname + ")"
    # each winner's minutes; past its last one, the state it won with is carried: their games on Hooked end at 8.8-10.2
    # minutes, and with no yardstick after that the mark never fell in a game lost later (rs261 lost 22:03, rs262 lost
    # 28:57, both "never below the players on both"). Ours under what a winner had when it won is under what won
    rows = {}
    for x, y in ws:
        rows[(x, y)] = {m: (mi, ei, ar, mx) for m, mi, ei, ar, mx in
                        c.execute("select minute,m_inc,e_inc,army,mex from stats where replay_id=? and team=? order by minute", (x, y))}
    last = max((max(r) for r in rows.values() if r), default=0)
    win = {}
    for m in range(1, 121):
        r, live = [], 0
        for k, by in rows.items():
            if not by:
                continue
            if m in by:
                r.append(by[m])
                live += 1
            elif m > max(by):
                r.append(by[max(by)])
        if not r:
            continue
        win[m] = {"n": live, "held": len(r) - live}
        for i, k in enumerate(("metal income", "energy income", "army", "extractors")):
            v = [q[i] for q in r if q[i] is not None]
            if not v:
                continue
            # "below" is under their median, the yardstick itself (was under 0.9 of it: a hand-picked share). "under every
            # winner" is under the weakest of them; with Hooked's three it is too loose to mark anything by: one winner
            # held one extractor and 7.2 metal income from 8:00, so rs261/rs262 (lost) were never under it and only
            # rs260 (won) was (offline over rs259-rs262, 2026-12-01)
            win[m][k] = statistics.median(v)
            win[m][k + " low"] = min(v)
    print(f"yardstick: the median of {len(ws)} 1v1 winners {where}, minutes 1-{last} (after a winner's game ended, the "
          f"state it won with); below = under their median")
    return win


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--map", default="Comet Catcher Remake 1.8")  # the 1v1 the goal is set on (v1a29 ran on Canis River by the old default)
    ap.add_argument("--side0", default="Armada")
    ap.add_argument("--side1", default="Cortex")
    ap.add_argument("--bonus1", type=int, default=None, help="the opponents' bonus in percent, 0-100; left out: tools/bonus.txt for BARb hard_aggressive")
    ap.add_argument("--minutes", type=float, default=0.0,
                    help="game-time cap (0, the default: none - the game ends when a side is dead; owner, 2026-12-01: \"what are you saying youll stop at 20\")")
    ap.add_argument("--opp", default="BARb:hard_aggressive", help="Anarva:anarva for self-play (phase 2)")
    ap.add_argument("--n1", type=int, default=1, help="opponents on the other side (1vN lane)")
    ap.add_argument("--n0", type=int, default=1, help="players on our side, team 0 first (8v8: --n0 8 --n1 8)")
    ap.add_argument("--ffa", action="store_true", help="free-for-all: every one of the --n1 opponents is a side of its own, at the map's own start places")
    ap.add_argument("--boxes", default="", help="start boxes 'l,r,t,b;l,r,t,b' for maps with no 1v1 replay")
    ap.add_argument("--tape-teams", default="", help="teams that record a decision tape (all when empty)")
    ap.add_argument("--stop", action="store_true",
                    help="stop the game at the swing. Off by default: the swing is found and printed and the game plays to "
                         "its end (owner, 2026-12-01: \"disable the stops to see how stuff plays out? full length from now "
                         "on\")")
    ap.add_argument("--no-post", action="store_true", help="skip the post-game assessment (check_game, symbolize, capture)")
    ap.add_argument("--no-capture", action="store_true", help="assess, but leave the deep capture to a later run")
    a = ap.parse_args()
    # the code that plays is a commit, kept with the game (owner, 2026-12-10: "every time you win a game, tag that code
    # in git so you can go back to it" / "store git hash with every replay"): no game on code that is not committed
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    git = lambda *c: subprocess.run(["git", *c], cwd=root, capture_output=True, text=True).stdout.strip()
    dirty = git("status", "--porcelain", "--untracked-files=no", "--", "core-rs")
    if dirty:
        sys.exit("REFUSED: the code under core-rs is not committed, so the game would have no commit to go back to:" + chr(10) + dirty)
    commit = git("rev-parse", "HEAD")
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "code.json"), "w", encoding="utf-8") as fh:
        json.dump({"commit": commit, "at": time.strftime("%Y-%m-%d %H:%M:%S"),
                   "one_leader": "ANV_ONE_LEADER" in os.environ}, fh)
    print(f"code: {commit}")
    a.no_stop = not a.stop
    win = players(a.map)
    cmd = [sys.executable, "tools/batch.py", a.out, "--games", "1", "--par", "1", "--me", "Anarva:anarva", "--opp", a.opp, "--n1", str(a.n1),
           "--n0", str(a.n0), "--boxes", a.boxes, "--tape-teams", a.tape_teams,
           "--side0", a.side0, "--side1", a.side1, *([] if a.bonus1 is None else ["--bonus1", str(a.bonus1)]), "--maps", a.map, "--game-minutes", str(a.minutes), "--minutes", str(a.minutes + 15 if a.minutes > 0 else 0)] + (["--ffa"] if a.ffa else [])
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    log = os.path.join(a.out, "g00", "infolog.txt")
    seen = 0
    samples = {}  # frame -> {team: values}
    mex = {}  # frame -> {team: extractors} (the tech line)
    behind = {s: 0 for s in STATS + ["energy income"]}
    swing = None
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import stop_gates
    watch, told = stop_gates.Watch(a.map), set()
    while swing is None or a.no_stop:
        # one more pass after the game ends: rs105's last minutes reached the log after the process had gone, and the loop
        # had already stopped reading (behind on income and army at 12:00 and 13:00, "no swing" printed)
        ended = proc.poll() is not None
        # headless runs ~15x real time (swe22: 7:18 in 29 s): a 5 s poll let the game run a minute past the swing
        if not ended:
            time.sleep(1)
        if not os.path.exists(log):
            if ended:
                break
            continue
        with open(log, "rb") as fh:
            fh.seek(seen)
            raw = fh.read()
        # only whole lines: a stats line caught half-written was skipped for good once the read moved past it
        cut = len(raw) if ended else raw.rfind(b"\n") + 1
        chunk = raw[:cut].decode("utf-8", errors="replace")
        seen += cut
        # the owner's stop gates (tools/stop_gates.py): each failure is told as it comes, with the players up to it, and
        # the game plays on to its end (owner, 2026-12-17: "make all the gates non game ending"; before, the first
        # failure stopped the game through the harness)
        watch.feed(chunk)
        for k, x in sorted(watch.fails.items(), key=lambda kx: kx[1]["secs"]):
            if k in told:
                continue
            told.add(k)
            print(f"GATE FAIL [{x['gate']}] at {x['when']}: {x['what']}: {x['evidence']} (played on)", flush=True)
            for ln in x["compare"][0]:   # the ultimate gate: every failure against the players up to it
                print("    " + ln, flush=True)
        for m in STAT.finditer(chunk):
            fr, team = int(m.group(1)), int(m.group(2))
            samples.setdefault(fr, {})[team] = values(m.groups())
        for m in TECH.finditer(chunk):
            mex.setdefault(int(m.group(1)), {})[int(m.group(2))] = int(m.group(3)) + int(m.group(4))
        for fr in sorted(samples):
            pair = samples[fr]
            if 0 not in pair or 1 not in pair or pair.get("done"):
                continue
            pair["done"] = True
            if fr < 30 * 30:  # the first half minute: both sides start equal
                continue
            # judged once a minute, where the players' stats are (theirs are per minute)
            m = fr // 1800
            if fr % 1800 != 0 or m not in win:
                continue
            for s2 in ("metal income", "army"):
                behind[s2] = behind[s2] + 1 if pair[0][s2] < win[m][s2] else 0
            if behind["metal income"] >= 2 and behind["army"] >= 2 and swing is None:
                swing = (fr, "economy and army", pair[0]["metal income"], win[m]["metal income"])
        if ended:
            break
    if swing is not None:
        if not a.no_stop:
            # the harness widget quits the game when it sees STOP (checked every 30 frames), so the demo, the infolog and
            # the tape are written whole; never a kill, which left 0-byte demos (smk368/369, swe432/435; CLAUDE.md §1)
            open(os.path.join(a.out, "g00", "LuaUI", "STOP"), "w").close()  # user widgets read only under LuaUI/
            proc.wait()
        fr, s, ours, theirs = swing
        what = "metal income" if s == "economy and army" else s
        # the mark is where we first ran behind on both two samples running; it reads as what it is, not a stop (owner,
        # 2026-12-01: "why does the web interface say swinged?")
        print(f"{'Below the players on both from' if a.no_stop else 'Stopped, below the players on both at'} {fr // 1800}:{fr // 30 % 60:02d} (frame {fr}): {s} - {what} ours {ours:.2f} vs the players {theirs:.2f}{' (played on)' if a.no_stop else ''}")
        table(samples[fr][0], win.get(fr // 1800, {}))
        # our decision lines from the half minute before
        txt = open(log, encoding="utf-8", errors="replace").read()
        lines = [l for l in txt.splitlines() if "[ANV" in l]
        sel = []
        for l in lines:
            mm = re.search(r"\]\[f=0*(\d+)\]", l)
            if mm and fr - 900 <= int(mm.group(1)) <= fr:
                sel.append(l.split("> ", 1)[-1][:220])
        print(f"--- our decision lines {fr // 1800}:{(fr - 900) // 30 % 60:02d}-{fr // 1800}:{fr // 30 % 60:02d} ({len(sel)}; last 40):")
        for l in sel[-40:]:
            print("   " + l)
    if swing is None or a.no_stop:
        # a game that stopped by crashing is no result (swe395: an AI access violation at 4:53 read as "even or ours")
        txt = open(log, encoding="utf-8", errors="replace").read() if os.path.exists(log) else ""
        crash = re.search(r"\]\[f=0*(\d+)\] Error: Exception: (.*)", txt)
        if crash or "Spring has crashed" in txt:
            fr = int(crash.group(1)) if crash else 0
            ai = "a skirmish AI" if "problem with a skirmish AI" in txt else "the engine"
            print(f"CRASH at {fr // 1800}:{fr // 30 % 60:02d} (frame {fr}) in {ai}: {crash.group(2) if crash else 'Spring has crashed'}")
        else:
            # the game's own end says who won: a commander killed before two samples ran behind is a loss, not "even or
            # ours" (rs044: ahead on income at 11:00 and 12:00, behind at 13:00, commander dead at 13:43)
            # the opponent it met, from BARb's own load line, never from the setting: v1a74-v1a78 were read as wins and
            # losses against hard_aggressive while BARb loaded `script\hard\init.as` (owner, 2026-12-21: "you still had
            # only hard even though you 'fixed it'")
            met = sorted(set(re.findall(r"BARbarIAn[^>]*>: Load script: \S*script\\(\w+)\\init\.as", txt)))
            want = a.opp.split(":", 1)[1] if a.opp.startswith("BARb:") else None
            print(f"BARb loaded: {', '.join(met) or 'none'}" + (f" - NOT the {want} asked: this game is no result against it" if want and met != [want] else ""))
            res = re.search(r"\[HARNESS\] RESULT winners=([\d,]*)", txt)
            # the end is when the last commander died (`decided`), before the blast that follows it; `final` in older games
            sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
            import game_files
            end_f = game_files.game_end(*(re.findall(p, txt) for p in game_files.END_LINES))[1]
            when = f" at {end_f // 1800}:{end_f // 30 % 60:02d}" if end_f else ""
            # "even or ours" was false: the stop judges only the economy and the army together, so a game can end behind on
            # any stat without a stop (rs209: army 1912 vs 2760 at 20:00 printed "every stat even or ours"). Say what the
            # stop judged, then the last sample, every stat, with where we are behind
            end = max(samples) if samples else 0
            fell = (f"below the players on both from {swing[0] // 1800}:{swing[0] // 30 % 60:02d}" if swing is not None
                      else "never below the players on both metal income and army two minutes running")
            # a game stuck in the AI's update, killed by run_match.py (its HUNG note): no result, a bug to replay
            hung = os.path.join(a.out, "g00", "HUNG")
            if os.path.exists(hung):
                print(open(hung, encoding="utf-8").read().strip())
            if res is None:
                print(f"RESULT: none, the game ran to {end // 1800}:{end // 30 % 60:02d}; {fell}")
            else:
                won = [int(x) for x in res.group(1).split(",") if x]
                verdict = "WIN" if 0 in won else ("DRAW" if not won else "LOSS")
                out_of = re.search(r"\[HARNESS\] place (\d+ of \d+)", txt)  # an FFA ends for us when we fall: `winners` are then those still standing
                if out_of:
                    verdict += f", place {out_of.group(1)}"
                print(f"RESULT: {verdict}{when} (winners={res.group(1) or '-'}); {fell}")
                if verdict == "WIN":
                    # a won game's code is tagged, and the tag pushed: the way back to it
                    tag = "win-" + os.path.basename(os.path.normpath(a.out))
                    git("tag", "-a", tag, commit, "-m", f"won {tag[4:]}{when} against {a.opp} on {a.map}")
                    git("push", "origin", tag)
                    print(f"tagged {tag} at {commit[:7]}" if git("tag", "-l", tag) else f"NOT TAGGED: {tag}")
            if samples:
                print("   minute by minute, ours against the players' median (n = their games still running):")
                fall, run = {}, {}
                for m in range(1, end // 1800 + 1):
                    if m * 1800 in samples and 0 in samples[m * 1800]:
                        ours = dict(samples[m * 1800][0])
                        if 0 in mex.get(m * 1800, {}):
                            ours["extractors"] = mex[m * 1800][0]
                        print(f"   {m:2d}:00", end="")
                        table(ours, win.get(m, {}), inline=True)
                        for k in ("metal income", "energy income", "army", "extractors"):
                            if k in ours and k in win.get(m, {}):
                                run[k] = run.get(k, 0) + 1 if ours[k] < win[m][k] else 0
                                if run[k] >= 2 and k not in fall:
                                    fall[k] = m - 1
                # each stat's first fall under the players' median two minutes running: the economy-and-army mark alone
                # never fell in rs262, under them on extractors from 3:00 and on army from 2:00
                print("   first under the players' median two minutes running: " + (", ".join(
                    f"{k} {v}:00" for k, v in sorted(fall.items(), key=lambda x: x[1])) or "never"))
    sys.stdout.flush()
    if not a.no_post:
        postgame(a.out, log, capture=not a.no_capture)


def split_log(game):
    """A game with two or more of our AIs on one side logs them into one infolog, each line ending ` @t<team>` (the
    engine's prefix names no team; v2a01: swing.py read team 0, check_game team 1, vs_winners both). Split as the
    in-memory game writes it: `infolog.txt` team 0, `infolog_t<k>.txt` each other team of ours; a line with no tag (the
    engine's, the harness's, an AI's before its setup was read) goes into each. The whole log is kept as
    `infolog_all.txt`, untouched. Returns the teams found (none in a game with no allies of ours)."""
    path = os.path.join(game, "infolog.txt")
    whole = os.path.join(game, "infolog_all.txt")
    if not os.path.exists(whole):
        if not os.path.exists(path):
            return []
        txt = open(path, encoding="utf-8", errors="replace").read()
        teams = sorted({int(t) for t in re.findall(r" @t(\d+)$", txt, re.M)})
        if not teams:
            return []
        shutil.copyfile(path, whole)
    lines = open(whole, encoding="utf-8", errors="replace").read().splitlines()
    teams = sorted({int(m.group(1)) for l in lines for m in [re.search(r" @t(\d+)$", l)] if m})
    base = min(teams)
    for t in teams:
        keep = []
        for l in lines:
            m = re.search(r" @t(\d+)$", l)
            if m is None:
                keep.append(l)
            elif int(m.group(1)) == t:
                keep.append(l[:m.start()])
        name = "infolog.txt" if t == base else f"infolog_t{t}.txt"
        with open(os.path.join(game, name), "w", encoding="utf-8") as fh:
            fh.write("\n".join(keep) + "\n")
    return teams


def postgame(out, log, capture=True):
    """Every game leaves its full assessment (CLAUDE.md §1, §3; owner, 2026-11-30: "run check_game on every game"):
    the checklist against the winners, a crash's frames in our source, and the deep capture with the blind view of our
    losses. Run here, after the game's engine has quit, so the capture's engine never runs beside a game (rs085's
    capture would have overlapped rs086, both started from separate shells)."""
    run = os.path.basename(os.path.normpath(out))
    py = [sys.executable]  # our own tools import their siblings (winprob, replaylib): no -I
    tools = os.path.dirname(os.path.abspath(__file__))
    game = os.path.join(out, "g00")
    teams = split_log(game)
    if teams:
        print(f"--- the log split by team (infolog_all.txt kept whole): {', '.join(f'team {t}' for t in teams)}")
    if os.path.exists(log) and re.search(r"SkirmishAI\.dll \[0x", open(log, encoding="utf-8", errors="replace").read()):
        print("--- crash frames in our source (tools/symbolize.py):")
        r = subprocess.run(py + [os.path.join(tools, "symbolize.py"), log], capture_output=True, text=True, encoding="utf-8", errors="replace")
        print((r.stdout + r.stderr).rstrip())
    print("--- checklist (tools/check_game.py):")
    r = subprocess.run(py + [os.path.join(tools, "check_game.py"), game], capture_output=True, text=True, encoding="utf-8", errors="replace")
    txt = r.stdout + r.stderr
    # the verdicts and where it started going wrong; the minute table stays in the file
    keep = txt[txt.find("  where it started"):] if "  where it started" in txt else txt[-3000:]
    print(keep.rstrip())
    with open(os.path.join(out, "check_game.txt"), "w", encoding="utf-8") as fh:
        fh.write(txt)
    if capture:
        deep_capture(out, run, game, py, tools)
    # the run's complete overview for the live page: every per-game tool, its output kept in <out>/overview/. With or without the
    # capture: it came after the capture alone, and with that left out to save time no tool ran on any game from v1a240 to v1a270
    print(f"--- overview (tools/overview.py {run}):")
    r = subprocess.run(py + [os.path.join(tools, "overview.py"), run], capture_output=True, text=True, encoding="utf-8", errors="replace")
    print((r.stdout + r.stderr).rstrip())


def deep_capture(out, run, game, py, tools):
    """The demo played back with everything recorded (`tools/game_view.py`), and the blind view of our losses"""
    # game_view.py capture reads runs/<run>/g*/demos/*.sdfz; a 0-byte demo can't be captured
    demos = [os.path.join(d, f) for d, _, fs in os.walk(game) for f in fs if f.endswith(".sdfz")]
    if not any(os.path.getsize(f) > 0 for f in demos):
        print("--- no demo with data: no deep capture")
        return
    # a game that died at load leaves a demo of its header alone: played back, the engine hung on it for 20 minutes at
    # 3.7 GB (gate05, a 1,106-byte demo). Played past load, the AI has logged a line
    logs = [os.path.join(d, f) for d, _, fs in os.walk(game) for f in fs if f == "infolog.txt"]
    if not any("[ANV-" in open(f, encoding="utf-8", errors="replace").read() for f in logs):
        print("--- the game never got past load: no deep capture")
        return
    print(f"--- deep capture (tools/game_view.py capture {run}), then the blind view of our losses:")
    r = subprocess.run(py + [os.path.join(tools, "game_view.py"), "capture", run], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode != 0:
        print("capture failed: " + (r.stdout + r.stderr)[-600:].rstrip())
        return
    r = subprocess.run(py + [os.path.join(tools, "game_view.py"), "blind", run], capture_output=True, text=True, encoding="utf-8", errors="replace")
    with open(os.path.join(out, "blind.txt"), "w", encoding="utf-8") as fh:
        fh.write(r.stdout + r.stderr)
    print("\n".join((r.stdout + r.stderr).rstrip().splitlines()[-15:]))


if __name__ == "__main__":
    main()

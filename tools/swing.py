"""Iterative method (owner, 2026-11-26): "monitor every stat - energy, metal, army, damage taken vs dealt. the moment it
swings to the enemy player, you should resign and rework yourself".

Runs one game against BARb (tools/batch.py), reads the harness's true stats for both teams as they are written, and stops
the game the first time we are behind on both the economy (metal income) and the army in two consecutive samples
(owner, 2026-11-30). Prints the moment, the stat, both sides'
values, and our decision lines from the half minute before it - the thing to fix next.

After the game it runs the post-game assessment (postgame): tools/check_game.py (to <out>/check_game.txt), a crash's
frames through tools/symbolize.py, and the deep capture with tools/game_view.py capture + blind (to <out>/blind.txt).

usage: python tools/swing.py runs/<out> [--map "Canis River v1.4"] [--side0 Armada --side1 Cortex] [--minutes 20]
       [--no-capture] [--no-post]
"""
import argparse
import os
import re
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


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--map", default="Canis River v1.4")
    ap.add_argument("--side0", default="Armada")
    ap.add_argument("--side1", default="Cortex")
    ap.add_argument("--minutes", type=float, default=0.0,
                    help="game-time cap (0, the default: none - the game ends when a side is dead; owner, 2026-12-01: \"what are you saying youll stop at 20\")")
    ap.add_argument("--opp", default="BARb:hard", help="Anarva:anarva for self-play (phase 2)")
    ap.add_argument("--n1", type=int, default=1, help="opponents on the other side (1vN lane)")
    ap.add_argument("--yardstick", choices=["barb", "winners"], default="barb",
                    help="winners: stop when we fall below 0.9 x the median 1v1 winner at that minute (replays.db, the "
                         "Armada bot-lab wins) on metal income, energy income or army - CLAUDE.md: compare with the best "
                         "players, not BARb")
    ap.add_argument("--stop", action="store_true",
                    help="stop the game at the swing. Off by default: the swing is found and printed and the game plays to "
                         "its end (owner, 2026-12-01: \"disable the stops to see how stuff plays out? full length from now "
                         "on\")")
    ap.add_argument("--no-post", action="store_true", help="skip the post-game assessment (check_game, symbolize, capture)")
    ap.add_argument("--no-capture", action="store_true", help="assess, but leave the deep capture to a later run")
    a = ap.parse_args()
    a.no_stop = not a.stop
    win = {}
    if a.yardstick == "winners":
        import sqlite3, statistics
        db = sqlite3.connect(os.path.join("runs", "replays.db")); c = db.cursor()
        q = ("select t.replay_id,t.team from teams t where t.won=1 and (select count(*) from teams t2 where t2.replay_id=t.replay_id)=2 "
             "and exists(select 1 from built b where b.replay_id=t.replay_id and b.team=t.team and b.unit='armcom') "
             "and exists(select 1 from built b where b.replay_id=t.replay_id and b.team=t.team and b.unit='armlab' and b.frame<3600)")
        ws = c.execute(q).fetchall()
        for m in range(1, 31):
            r = [c.execute("select m_inc,e_inc,army from stats where replay_id=? and team=? and minute=?", (x, y, m)).fetchone() for x, y in ws]
            r = [v for v in r if v]
            if len(r) >= len(ws) // 2:  # a minute most winners' games still reach
                win[m] = {"metal income": statistics.median(v[0] for v in r), "energy income": statistics.median(v[1] for v in r),
                          "army": statistics.median(v[2] for v in r)}
        print(f"yardstick: median of {len(ws)} Armada bot-lab 1v1 winners, minutes {min(win)}-{max(win)}")
    cmd = [sys.executable, "tools/batch.py", a.out, "--games", "1", "--par", "1", "--me", "Anarva:anarva", "--opp", a.opp, "--n1", str(a.n1),
           "--side0", a.side0, "--side1", a.side1, "--maps", a.map, "--game-minutes", str(a.minutes), "--minutes", str(a.minutes + 15 if a.minutes > 0 else 0)]
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    log = os.path.join(a.out, "g00", "infolog.txt")
    seen = 0
    samples = {}  # frame -> {team: values}
    behind = {s: 0 for s in STATS + ["energy income"]}
    swing = None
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
        for m in STAT.finditer(chunk):
            fr, team = int(m.group(1)), int(m.group(2))
            samples.setdefault(fr, {})[team] = values(m.groups())
        for fr in sorted(samples):
            pair = samples[fr]
            if 0 not in pair or 1 not in pair or pair.get("done"):
                continue
            pair["done"] = True
            if fr < 30 * 30:  # the first half minute: both sides start equal
                continue
            if win:
                m = fr // 1800
                if fr % 1800 == 0 and m in win:
                    for s2 in ("metal income", "energy income", "army"):
                        ours = pair[0][s2]
                        worse = ours < win[m][s2] * 0.9
                        behind[s2] = behind[s2] + 1 if worse else 0
                        if behind[s2] >= 2 and swing is None:
                            swing = (fr, s2 + " vs winners", ours, win[m][s2])
                continue
            for s in JUDGED:
                ours, theirs = pair[0][s], pair[1][s]
                if s == "energy short":
                    # energy matters when it runs out: ours short while theirs isn't (more income spent is no gap)
                    worse = pair[0][s] > 0 and pair[1][s] == 0
                elif s in ("damage share", "kill share"):
                    # behind by more than a tenth, as every other stat: "below 0.5" stopped swe27 at 5:00 on kill share
                    # 0.40 vs 0.43 (about 4 kills against 6 losses) while we led in army 691 vs 460 and buildings
                    # ...and only once the metal exchanged reaches a tenth of what the smaller side owns: a smaller exchange
                    # can't move what either side holds by the tenth every stat is judged by. On hp, one scout Rover's death
                    # (102-209 hp in all) stopped swe312/314 while we led income 15.8 vs 8.9 and army 440 vs 240
                    held = min(pair[0]["army+buildings"], pair[1]["army+buildings"])
                    worse = (ours > 0 or theirs > 0) and ours < theirs * 0.9 and pair[0]["exchange"] * 10 >= held
                elif s == "army":
                    # ...and, as the shares, only a gap that is a tenth of what the smaller side holds: an army 80 short
                    # (186 vs 266) stopped swe334 at 3:00 while we led income 15.8 vs 11.2 and extractors 6 vs 4; the
                    # same in swe318/321/332 (spectator summaries swe314-338)
                    held = min(pair[0]["army+buildings"], pair[1]["army+buildings"])
                    worse = ours < theirs * 0.9 and (theirs - ours) * 10 >= held
                else:
                    # a swing is a real gap, not a build finishing a few seconds later: behind by more than a tenth
                    worse = ours < theirs * 0.9
                behind[s] = behind[s] + 1 if worse else 0
            # outplayed = behind on the economy AND on the army, two samples running (owner, 2026-11-30: "stop only if the
            # player is behind on both the economy and the army"). Any one stat stopped games we led: smk380 stopped at 5:00
            # on damage share (raids took 2 extractors, a radar, 2 Rovers) with army 1241 vs 473 and all we own 4311 vs 3523.
            # The other stats are printed at the stop, not judged.
            if behind["metal income"] >= 2 and behind["army"] >= 2 and swing is None:
                swing = (fr, "economy and army", pair[0]["metal income"], pair[1]["metal income"])
        if ended:
            break
    if swing is not None:
        if not a.no_stop:
            # the harness widget quits the game when it sees STOP, so the demo is written (a taskkill left it 0 bytes); the
            # kill stays for a game that doesn't quit - only our own game's process tree (never a spring the owner plays)
            open(os.path.join(a.out, "g00", "LuaUI", "STOP"), "w").close()  # user widgets read only under LuaUI/
            try:
                proc.wait(timeout=60)
            except subprocess.TimeoutExpired:
                subprocess.run(["taskkill", "/F", "/T", "/PID", str(proc.pid)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                try:
                    proc.wait(timeout=60)
                except subprocess.TimeoutExpired:
                    proc.kill()
        fr, s, ours, theirs = swing
        what = "metal income" if s == "economy and army" else s
        # the mark is where we first ran behind on both two samples running; it reads as what it is, not a stop (owner,
        # 2026-12-01: "why does the web interface say swinged?")
        print(f"{'Behind on both from' if a.no_stop else 'Stopped, behind on both at'} {fr // 1800}:{fr // 30 % 60:02d} (frame {fr}): {s} - {what} ours {ours:.2f} vs {'winners median' if win else 'BARb'} {theirs:.2f}{' (played on)' if a.no_stop else ''}")
        last = samples[fr]
        for k in STATS:
            print(f"   {k:15} ours {last[0][k]:9.2f}  BARb {last[1][k]:9.2f}")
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
            res = re.search(r"\[HARNESS\] RESULT winners=([\d,]*)", txt)
            # the end is when the last commander died (`decided`), before the blast that follows it; `final` in older games
            fin = [int(x) for x in re.findall(r"\[HARNESS\] (?:decided|final) f=(\d+)", txt)]
            when = f" at {fin[0] // 1800}:{fin[0] // 30 % 60:02d}" if fin else ""
            # "even or ours" was false: the stop judges only the economy and the army together, so a game can end behind on
            # any stat without a stop (rs209: army 1912 vs 2760 at 20:00 printed "every stat even or ours"). Say what the
            # stop judged, then the last sample, every stat, with where we are behind
            end = max(samples) if samples else 0
            fell = (f"behind on both from {swing[0] // 1800}:{swing[0] // 30 % 60:02d}" if swing is not None
                      else "never behind on both metal income and army two samples running")
            if res is None:
                print(f"RESULT: none, the game ran to {end // 1800}:{end // 30 % 60:02d}; {fell}")
            else:
                won = [int(x) for x in res.group(1).split(",") if x]
                verdict = "WIN" if 0 in won else ("DRAW" if not won else "LOSS")
                print(f"RESULT: {verdict}{when} (winners={res.group(1) or '-'}); {fell}")
            if samples:
                last = samples[end]
                print(f"   last sample {end // 1800}:{end // 30 % 60:02d}:")
                for k in STATS:
                    o, t = last[0][k], last[1][k]
                    # energy short is the one stat where less is better
                    lo, hi = (t, o) if k == "energy short" else (o, t)
                    mark = "  <- behind" if lo < hi * 0.9 else ("  <- ahead" if hi < lo * 0.9 else "")
                    print(f"   {k:15} ours {o:9.2f}  BARb {t:9.2f}{mark}")
    sys.stdout.flush()
    if not a.no_post:
        postgame(a.out, log, capture=not a.no_capture)


def postgame(out, log, capture=True):
    """Every game leaves its full assessment (CLAUDE.md §1, §3; owner, 2026-11-30: "run check_game on every game"):
    the checklist against the winners, a crash's frames in our source, and the deep capture with the blind view of our
    losses. Run here, after the game's engine has quit, so the capture's engine never runs beside a game (rs085's
    capture would have overlapped rs086, both started from separate shells)."""
    run = os.path.basename(os.path.normpath(out))
    py = [sys.executable]  # our own tools import their siblings (winprob, replaylib): no -I
    tools = os.path.dirname(os.path.abspath(__file__))
    game = os.path.join(out, "g00")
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
    if not capture:
        return
    # game_view.py capture reads runs/<run>/g*/demos/*.sdfz; a 0-byte demo can't be captured
    demos = [os.path.join(d, f) for d, _, fs in os.walk(game) for f in fs if f.endswith(".sdfz")]
    if not any(os.path.getsize(f) > 0 for f in demos):
        print("--- no demo with data: no deep capture")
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
    # the run's complete overview for the live page: every per-game tool, its output kept in <out>/overview/
    print(f"--- overview (tools/overview.py {run}):")
    r = subprocess.run(py + [os.path.join(tools, "overview.py"), run], capture_output=True, text=True, encoding="utf-8", errors="replace")
    print((r.stdout + r.stderr).rstrip())


if __name__ == "__main__":
    main()

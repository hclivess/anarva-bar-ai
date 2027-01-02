"""A run's complete overview: every per-game tool run on it, each output kept in runs/<run>/overview/<tool>.txt with an
index (overview/index.json: the tool, what it answers, its command, exit code and time). The live page
(tools/live.py, http://localhost:8790/?run=<run>) shows them beside the notes and every subsystem's log, so all the work
done on a game is in one place (owner, 2026-12-01: "all work done on a replay should be in that page as an overview,
every subsystem logged, every tool used, a complete overview of a run").

swing.py runs it after every game; by hand: python tools/overview.py rs218 [--only check_game,fights]

A tool added for single games is added to STEPS here, in the same step (CLAUDE.md §1: when a tool changes, the tools that
read its output change with it).
"""
import argparse
import json
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PY = [sys.executable, "-I"]
CARGO_ENV = dict(os.environ, CARGO_TARGET_DIR="target/tools")


def mapname(g):
    """the map the game was played on, from its start script (the yardstick is the players who won on that map)"""
    try:
        m = re.search(r"mapname\s*=\s*([^;]+);", open(os.path.join(g, "script.txt"), encoding="utf-8", errors="replace").read(), re.I)
    except OSError:
        return None
    return m.group(1).strip() if m else None


# what a memory game (runs/sim/<name>: play.txt, truth.txt, no demo) cannot give a tool, by tool: these are skipped there
# with the reason kept in their output, never run into a traceback (sim/ha_0, 2026-12-21: 12 of 28 tools exited 1 or 101
# on missing captures and tapes, and the real faults among them were lost in the noise)
NOT_IN_MEMORY = {
    "guard_rings": "needs the recorder's places and orders of a real game",
    "ballistics": "needs the harness's places and the four players' tapes of a real game",
    "diverge": "compares a real game with memory games of its code; this is one",
    "decide": "replays a real game's tape; a memory game is today's code already",
    "blind": "needs the deep capture of a demo; a memory game has none",
    "fights": "needs the deep capture of a demo; a memory game has none",
    "timeline": "needs the deep capture of a demo; a memory game has none",
    "belief": "needs the deep capture of a demo; a memory game has none (stances.py reads belief against truth)",
    "sim_parts": "needs the deep capture of a demo; a memory game has none",
    "eco": "needs the deep capture of a demo; a memory game has none",
}


def memory(run):
    return os.path.exists(os.path.join(ROOT, "runs", run, "g00", "play.txt"))


def steps(run):
    g = os.path.join("runs", run, "g00")
    t = lambda name: os.path.join("tools", name)  # noqa: E731
    cargo = ["cargo", "run", "-q", "--release", "--example"]
    return [
        # (name, what it answers, command, working dir, env)
        ("gates", "every gate on this game, each fault told once: what refuses (the owner's stop gates, the decision gates held "
         "at 0) set against the same-map winners' games up to the same moment, then the work, the furthest above its bar first",
         PY + [t("gates.py"), g], ROOT, None),
        ("decision_gate", "every fault of every gate in full, one line each: for the evidence behind a line of `gates`",
         PY + [t("decision_gate.py"), g], ROOT, None),
        ("diverge", "memory against this real game: its code's Brain played at least 4 times in memory in today's world on "
         "this map (mem_of.py, made when missing); every quantity (metal, energy, army, buildings, extractors, constructors, "
         "labs, kills, losses, stalls, the army's modes, every [ANV-*] tag's rate) the real game had outside every memory game",
         PY + [t("diverge.py"), "--of", os.path.join("runs", run)], ROOT, None),
        ("check_game", "the checklist: waste, stalls, army use, micro, the winners' curves, where it went wrong",
         PY + [t("check_game.py"), g], ROOT, None),
        ("vs_winners", "ours against the 1v1 winners on this game's map (players, not BARb), minute by minute to 15:00 "
         "and the opener, gaps ranked by their spread",
         PY + [t("vs_winners.py")] + (["--map", mapname(g)] if mapname(g) else []) + ["--minutes", "15",
                                                                                       os.path.join("runs", run)], ROOT, None),
        ("composition", "what each side put its metal into, window by window: army by tier, defences, constructors, economy "
         "and labs, and the army's leading units, ours against the same-map 1v1 winners (players, not BARb)",
         PY + [t("composition.py"), os.path.join("runs", run)] + (["--map", mapname(g)] if mapname(g) else []), ROOT, None),
        ("ledger", "every game of the series cell by cell against the same-map winners, `v` where a game is worse than an "
         "earlier one reached: where a regression came in (PROCESS.md 5b)",
         PY + [t("ledger.py")] + (["--map", mapname(g)] if mapname(g) else []), ROOT, None),
        ("stances", "what each part of the AI was set to do: the army's stance by minute against what it thought they had and the truth, raids, hunts, the commander, retreats, guard posts, what the economy was short of", PY + [t("stances.py"), run], ROOT, None),
    ("issues", "each ask of the issues opened by hand (docs/issues_manual.json) and what this game did on it, against the same-map 1v1 winners", PY + [t("issues.py"), run], ROOT, None),
    ("tiers", "when each side finished its first T2/T3 lab and first T2/T3 unit, next to the same-map 1v1 winners'",
         PY + [t("tiers.py"), run], ROOT, None),
        ("blind", "each of our losses: was its killer seen, heard, targeted (needs the deep capture)",
         PY + [t("game_view.py"), "blind", run], ROOT, None),
        ("belief", "what we believed of the enemy (army, income, places) against the truth, minute by minute (needs the deep capture)",
         PY + [t("belief.py"), run], ROOT, None),
        ("fights", "each attack: the forecast at its start against what happened (needs the deep capture)",
         PY + [t("game_view.py"), "fights", run], ROOT, None),
        ("timeline", "the truth and our decisions, frame by frame (needs the deep capture)",
         PY + [t("game_view.py"), "timeline", run], ROOT, None),
        ("army_moves", "where our army stood and fought each minute (centre, leading group, groups, where its damage landed) "
         "against the same-map 1v1 winners' (needs the deep capture; ours is team 0)",
         PY + [t("army_moves.py"), "--ours", f"ours-{run}:0", "--until", "30"] + (["--map", mapname(g).split(" ")[0]] if mapname(g) else []),
         ROOT, None),
        ("local_mix", "army composition where it fought: each group of ours against the group of theirs it met, both sides' "
         "kinds, reach and the metal each lost there; then by pairing (needs the deep capture; ours is team 0)",
         PY + [t("local_mix.py"), f"ours-{run}", "--team", "0", "--rows", "24"], ROOT, None),
        ("raid_check", "the raid forecast against the enemy's armed units that came",
         PY + [t("raid_check.py"), run], ROOT, None),
        ("raid_stop", "raids met before they harm: every armed unit of theirs on our half, met before it killed, only "
         "after, or never, against the same-map 1v1 winners (owner: \"you should prevent raids\")",
         PY + [t("raid_stop.py"), f"ours-{run}", "--to", "15:00"] + (["--map", mapname(g)] if mapname(g) else []),
         ROOT, None),
        ("hold_check", "each spot's survival price against what happened to the building: the first raid on it, or none came",
         PY + [t("hold_check.py"), run], ROOT, None),
        ("scale_close", "how each player of ours scales its energy: first Fusion Reactor, small generators, churn, metal lying",
         PY + [t("scale_close.py"), run], ROOT, None),
        ("clear_close", "old generators reclaimed for a larger one, and whether it was built (CLAUDE.md: close every forecast)",
         PY + [t("clear_close.py"), run], ROOT, None),
        ("army_close", "the fighters our labs were forecast to make in the next 60 and 120 s, which hold each new spot, against "
         "the fighters made (CLAUDE.md: close every forecast)", PY + [t("army_close.py"), os.path.join(g, "infolog.txt")], ROOT, None),
        ("expand_close", "when the chosen orders said our next extractors would stand, against when they stood (CLAUDE.md: close "
         "every forecast)", PY + [t("expand_close.py"), os.path.join(g, "infolog.txt")], ROOT, None),
        ("fight_close", "each army fight's forecast closed with what happened: what the squad sent was forecast to lose and "
         "kill, against what it lost and what died at the place (CLAUDE.md: close every forecast)",
         PY + [t("fight_close.py"), g, "--worst", "8"], ROOT, None),
        ("owner_warnings", "every remark of the owner's in issue 156 that this game can be checked for, by the metal it cost (read first)",
         [sys.executable, "-P", "-X", "utf8", t("owner_warnings.py"), run], ROOT, None),
        ("first_losses", "what each side lost to the other in its first ten minutes, by class, and whether it was outnumbered",
         [sys.executable, "-P", "-X", "utf8", t("first_losses.py"), run], ROOT, None),
        ("kept_close", "how long our extractors stood against what they were priced to",
         PY + [t("kept_close.py"), run], ROOT, None),
        ("mend_close", "how much of their fighters' lost health each side got back, and how our trips to a repairer ended",
         [sys.executable, "-P", "-X", "utf8", t("mend_close.py"), run], ROOT, None),
        ("army_scale", "how each side scaled its army, five minutes a row: Construction Turrets, build power at an advanced lab and into fighters, the share in heavy "
         "units, what they killed for each metal lost", PY + [t("army_scale.py"), run], ROOT, None),
        ("price_close", "what the labs were told each fighter is worth in a fight against what the kind truly did over all our real games",
         PY + [t("price_close.py"), run], ROOT, None),
        ("attacks", "each attack's story: sent when, with how many, at what, how it ended, and those given up while ahead; then what "
         "the parties took, by size", PY + [t("attacks.py"), run], ROOT, None),
        ("contacts", "every meeting of fighters: the odds on the spot, who walked in, how much of each side had a foe in range, what the others did",
         [sys.executable, "-P", "-X", "utf8", t("contacts.py"), run, "2", "200"], ROOT, None),
        ("hunt_arrive", "are a hunt's hunters there together when the first meets the raider: own hunts, and those joined with allies",
         [sys.executable, "-P", "-X", "utf8", t("hunt_arrive.py"), run], ROOT, None),
        ("join_close", "each fight micro joined, closed unit by unit: the damage and loss forecast against what the fight's "
         "units did, and the units that never hit, by which assumption broke (needs truth.txt: memory games)",
         PY + [t("join_close.py"), os.path.join("runs", run), "--worst", "8"], ROOT, None),
        ("com_close", "the commander's priced risk against the fighters that stood on the trip (a real game "
         "needs its capture)", PY + [t("com_close.py"), os.path.join("runs", run)], ROOT, None),
        ("unseen_close", "their army as we reckoned it against the army that stood (1v1s with a recording)",
         PY + [t("unseen_close.py"), os.path.join("runs", run)], ROOT, None),
        ("walk_close", "each builder's walk forecast against the walk it made, over the Brain's pieces and the fine field "
         "(needs truth.txt with bpos rows: memory games)", PY + [t("walk_close.py"), os.path.join("runs", run)], ROOT, None),
        ("pick_close", "each job's forecast finish against when the building was done (needs truth.txt: memory games)",
         PY + [t("pick_close.py"), g], ROOT, None),
        ("finish_close", "the same jobs, split by how many frames of ours stood open at once (needs truth.txt: memory games)",
         PY + [t("finish_close.py"), os.path.join("runs", run)], ROOT, None),
        ("claim_close", "the extractors we forecast them to have against those that stood (needs truth.txt: memory games)",
         PY + [t("claim_close.py"), os.path.join("runs", run)], ROOT, None),
        ("gone_close", "how long each extractor our raids killed was forecast to stay gone against how long it did (a real "
         "game needs its capture)", PY + [t("gone_close.py"), os.path.join("runs", run)], ROOT, None),
        ("watch", "what a person watching the map would notice: crowds, empty sides, starts, buildings lost with nobody near",
         PY + [t("watch.py"), run, "--no-pics"], ROOT, None),
        ("reclaim_close", "how many builders were told to die at a wreck or a repair, and how many did",
         PY + [t("reclaim_close.py"), os.path.join("runs", run)], ROOT, None),
        ("way_close", "how many builders were told to die on their way, and how many did",
         PY + [t("way_close.py"), os.path.join("runs", run)], ROOT, None),
        ("help_close", "raiders at an ally's base our teams went to help against, and who fell alone beside an ally's army",
         PY + [t("help_close.py"), os.path.join("runs", run)], ROOT, None),
        ("lab_close", "constructors our teams bought of an ally's advanced lab, and labs built where an ally's could serve",
         PY + [t("lab_close.py"), os.path.join("runs", run)], ROOT, None),
        ("bases", "our base beside the winners', the largest gap first: the next work (4v4)",
         [sys.executable, "-P", "-X", "utf8", t("bases.py"), run], ROOT, None),
        ("habits", "how our side builds beside the winners: wind in rows, advanced constructors and what they upgrade (4v4)",
         [sys.executable, "-P", "-X", "utf8", t("habits.py"), run], ROOT, None),
        ("spent", "where each side's metal went, by minute, and how much of it was lost",
         PY + [t("spent.py"), os.path.join("runs", run)], ROOT, None),
        ("share_close", "what our allied teams sent each other, the gifts regretted, and who stood empty beside a full ally",
         PY + [t("share_close.py"), os.path.join("runs", run)], ROOT, None),
        ("bomb_close", "each bomber run: what it was forecast to kill and lose against what it did, "
         "and the damage no known gun accounts for", PY + [t("bomb_close.py"), os.path.join("runs", run)], ROOT, None),
        ("trade", "the trade by metal: what each kind of ours lost and to what, what each kind of ours killed; frames lost "
         "counted apart (CLAUDE.md: rank the faults by metal lost)", PY + [t("trade.py"), g], ROOT, None),
        ("micro", "micro faults, ours beside the opponent's in the same game: damage turned into kills, fire taken unanswered "
         "or from shorter reach, hurt units kept, deaths outnumbered, late joiners, the largest fights (needs the deep "
         "capture; owner: \"a specialized tool for analyzing micro failures\")", PY + [t("micro.py"), os.path.join("runs", run) if memory(run) else run], ROOT, None),
        ("eco", "economy faults, ours beside the opponent's, per minute: income, metal used, wasted and held, stalls, "
         "extractors, builders and build power, labs (needs the deep capture; owner: \"eco and micro are two completely "
         "different concepts\")", PY + [t("eco.py"), run], ROOT, None),
        ("walled", "whether our buildings walled ground in: pockets a walker as wide as our widest can stand on but not leave, "
         "by minute, with the buildings put up before each new one (a real game needs the deep capture)",
         PY + [t("walled.py"), g], ROOT, None),
        ("sim_check", "the economy model replayed on every logged state against the harness truth",
         cargo + ["sim_check", "--", os.path.join("..", g)], os.path.join(ROOT, "core-rs"), CARGO_ENV),
        ("sim_bias", "the 30 s economy forecast against the stores 30 s later, by minute (bias and error)",
         PY + [t("sim_bias.py"), g], ROOT, None),
        ("guard_rings", "our units told to follow each other in a ring, so that none goes anywhere: when, who, how many follow",
         [sys.executable, "-P", "-X", "utf8", t("guard_rings.py"), run], ROOT, None),
        ("ballistics", "each shell gun's flight (time, angle down, how far behind the target it still hits), what share of its fire "
         "landed by the target's speed and distance, and whether aiming at the front of a walking group landed more",
         [sys.executable, "-P", "-X", "utf8", t("ballistics.py"), run], ROOT, None),
        ("sim_parts", "each part the economy model starts from (income, draw, converters) against the engine at the same frame "
         "(needs the deep capture)", PY + [t("sim_parts.py"), run], ROOT, None),
        ("decide", "every decision log replayed from the game's tape with today's code (compare with the subsystems above)",
         cargo + ["decide", "--", os.path.join("..", g), "--grep", "[ANV-"], os.path.join(ROOT, "core-rs"), CARGO_ENV),
    ] + ([
        # an in-memory game (`play`, runs/sim/<name>): its world against the recorded game its tape came from
        ("play_check", "the in-memory world's build timeline against the recorded game its tape came from",
         PY + [t("play_check.py"), g], ROOT, None),
    ] if os.path.exists(os.path.join(ROOT, g, "play.txt")) else [])


# the tools that close a forecast against the in-memory world's truth.txt (a real game leaves none)
NEEDS_TRUTH = {"walk_close", "pick_close", "finish_close", "claim_close"}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--only", default="", help="comma-separated tool names")
    a = ap.parse_args()
    # the run's name under runs/; a path given (`runs/sim/ha_0`) is taken back to it (it made runs/runs/sim/ha_0 before)
    a.run = a.run.replace("\\", "/").rstrip("/")
    a.run = a.run[len("runs/"):] if a.run.startswith("runs/") else a.run
    out = os.path.join(ROOT, "runs", a.run, "overview")
    os.makedirs(out, exist_ok=True)
    idx_path = os.path.join(out, "index.json")
    try:
        with open(idx_path, encoding="utf-8") as fh:
            index = {e["name"]: e for e in json.load(fh)}
    except (OSError, ValueError):
        index = {}
    only = {x for x in a.only.split(",") if x}
    for name, what, cmd, cwd, env in steps(a.run):
        if only and name not in only:
            continue
        t0 = time.time()
        # the closings that read the world's own truth have nothing to read on a real game: said, not crashed
        no_truth = name in NEEDS_TRUTH and not os.path.exists(os.path.join(ROOT, "runs", a.run, "g00", "truth.txt"))
        if no_truth or memory(a.run) and name in NOT_IN_MEMORY:
            why = "no truth.txt (a real game)" if no_truth else f"a memory game: {NOT_IN_MEMORY[name]}"
            text, rc = f"skipped: {why}\n", 0
            with open(os.path.join(out, name + ".txt"), "w", encoding="utf-8") as fh:
                fh.write(text)
            index[name] = {"name": name, "what": what, "cmd": " ".join(cmd), "rc": "skip", "secs": 0.0,
                           "at": time.strftime("%Y-%m-%d %H:%M:%S")}
            print(f"{name:12s} skipped: {why}")
            continue
        try:
            r = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8",
                               errors="replace", timeout=900)
            text, rc = (r.stdout or "") + (("\n--- stderr\n" + r.stderr) if r.stderr.strip() else ""), r.returncode
        except (OSError, subprocess.TimeoutExpired) as e:
            text, rc = repr(e), -1
        secs = time.time() - t0
        with open(os.path.join(out, name + ".txt"), "w", encoding="utf-8") as fh:
            fh.write(text)
        index[name] = {"name": name, "what": what, "cmd": " ".join(cmd), "rc": rc, "secs": round(secs, 1),
                       "at": time.strftime("%Y-%m-%d %H:%M:%S")}
        print(f"{name:12s} rc={rc} {secs:5.1f}s {len(text):7d} chars")
    order = [s[0] for s in steps(a.run)]
    with open(idx_path, "w", encoding="utf-8") as fh:
        json.dump(sorted(index.values(), key=lambda e: order.index(e["name"]) if e["name"] in order else len(order)),
                  fh, indent=1)


if __name__ == "__main__":
    main()

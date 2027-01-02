"""Names every tool of this project in the README, by what it is for, in its own words.

Owner, 2027-01-02: "that deep thing needs to be in the readme too and all the tools named". Each tool's line is the first sentence of its own description (or of
its entry in docs/wiki/tools.md), so a tool is described in one place. A tool without a group here or without a description fails the test.

    python -I -X utf8 tools/tool_names.py           writes the list between the README's two marks"""
import ast
import glob
import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
START, END = "<!-- tools: written by tools/tool_names.py -->", "<!-- /tools -->"
GROUPS = [
    ("Playing and practising", "next_game swing batch run_match e2e speed1 practice scenarios attack puppet recorded_foe night_suite firing_range walled mem_of game_files freeze"),
    ("Watching a game", "live overview watch brief game_view trace_replay team_logs stances indicators logic question_counts check_game owner_warnings issues ledger symbolize sync_check"),
    ("Roles and the team", "vs_grower pace_close where_raided share_close help_close lab_close scale_close calls_close home_close saved_close stay_close kept_close"),
    ("The Academy: knowing the units", "academy duel duel_told why_worse press mix_ab base_fight keeps_distance price_close unit_trades real_fire ballistics shots kind_worth kind_close unit_close did_close range_use tower_worth composition local_mix mix tiers hands hands_*"),
    ("Fights and attacks", "attacks standing trades trade fights fight_close join_close odds_close army_close army_moves outweighed when_strong where_rest bystand onway order_losses order_trades move_deaths "
     "party_backtest players_fight fighters_where first_losses early_dead lost_where squads contacts hunt_arrive hunt_close chase_close bomb_close tactics micro guard_rings mend_close"),
    ("Holding ground", "front_close line_manned line_leaks raid_cases raid_check raid_met raid_stop guard_at ext_guard ext_hazard ext_lost hold_check gone_close claim_close"),
    ("Economy and building", "eco army_scale bases habits spent early_spend estall ewait_close expand_close finish_close pick_close clear_close reclaim_close walk_close way_close com_close turrets_close "
     "mex_* map_metal sim_bias sim_parts"),
    ("What we believe against what is true", "belief unseen_close diverge play_check parity on_what"),
    ("Comparing versions", "versions score same replay_orders vs_winners winprob analyst"),
    ("Learning from players", "fetch_replays fetch_leaderboard fetch_vsbots run_replay replay_db replay_deep replay_view replaylib build_library cluster_replays analyze_* chat_study strategy "
     "viz_replays viz_units"),
    ("Gates and tests", "gate same_sum same_play gates gates_back stop_gates decision_gate issue_gates calls_gate perf_check comment_gate decider_gate line_gate world_gate prove_test tool_tests"),
    ("Keeping the project in order", "push_main land remark prune_sims tool_names wiki_page wiki_refs rapid_extract gen_bindings gen_tape model_mids map_picture make_live_gif make_sim_gif"),
]


def group_of(name):
    """The group of a tool, by its name or the start of it, or None"""
    return next((g for g, names in GROUPS for n in names.split() if n == name or n.endswith("*") and name.startswith(n[:-1])), None)


def first_sentence(text, name):
    """The first sentence of a description, without commands, sources or the tool's own name before it, at most some 110 letters"""
    t = re.sub(r"\s+", " ", re.split(r"\n\s*\n|\n\s*(?:python|Usage)", text.strip())[0])
    t = re.sub(r"`(?:python|tools/)[^`]*`[:,]?\s*", "", t)
    t = re.sub(r"\((?:[^()]|\([^()]*\))*\)", "", t)                       # asides: sources, quotes, paths
    t = re.sub(rf"^{name}(?:\.py)?\b[^:.]*[:.]\s*", "", t).strip(" :,-")
    t = re.sub(r"\s+([,.:;])", r"\1", t)
    s = re.split(r"(?<=[a-z0-9\"`?])[.?](?:\s|$)|;\s", t)[0].strip(" .:,")
    s = re.split(r":? python ", re.sub(r"\s+", " ", s))[0]
    if len(s) > 110 and len(s.split(": ")[0]) in range(28, 111):
        s = s.split(": ")[0]
    if len(s) > 110:
        s = re.sub(r"[\s,:(]+\S*$", "", s[:110]) + " ..."
    return s[:1].upper() + s[1:]


def about(path, wiki):
    """What a tool is for: its description, else its opening comment, else its entry in the wiki; "" where there is none"""
    name = os.path.basename(path)[:-3]
    with open(path, encoding="utf-8") as fh:
        src = fh.read()
    entry = re.search(rf"`tools/{name}\.py[^`]*`[:,]? (.+)", wiki)
    top = re.match(r"((?:#(?!!).*\n)+)", src)
    text = ast.get_docstring(ast.parse(src)) or (entry and entry[1]) or (top and re.sub(r"(?m)^# ?", "", top[1])) or ""
    return first_sentence(text, name)


def listing():
    """The README's list, a fold for each group"""
    with open(os.path.join(ROOT, "docs", "wiki", "tools.md"), encoding="utf-8") as fh:
        wiki = fh.read()
    by = {g: [] for g, _ in GROUPS}
    for p in sorted(glob.glob(os.path.join(ROOT, "tools", "*.py"))):
        n = os.path.basename(p)[:-3]
        by[group_of(n)].append(f"- [`{n}`](tools/{n}.py): {about(p, wiki)}")
    return "\n\n".join(f"<details><summary><b>{g}</b> ({len(rows)})</summary>\n\n" + "\n".join(rows) + "\n\n</details>" for g, rows in by.items())


def main():
    p = os.path.join(ROOT, "README.md")
    with open(p, encoding="utf-8", newline="") as fh:
        s = fh.read()
    nl = "\r\n" if "\r\n" in s else "\n"
    s = s.replace("\r\n", "\n")
    i, j = s.index(START) + len(START), s.index(END)
    s = s[:i] + "\n" + listing() + "\n" + s[j:]
    with open(p, "w", encoding="utf-8", newline="") as fh:
        fh.write(s.replace("\n", nl))


if __name__ == "__main__":
    main()

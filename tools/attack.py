#!/usr/bin/env python3
"""An attack that decided a top player's game, fought by Anarvā in the real engine.

Owner, 2026-12-22: "pick up at different times of best player top player replays and go from there" / "use pupeteer to
replay specific user attacks and advances that decided the game and try to fight them" / "make this a routine".

The recorded game is set up in the engine --lead seconds before --at: every unit, wreck, store and standing order as the
record has them, nothing of the game before played (a replay from the start drifted 14-49%, and ea25036b's was over by 8:30).
The puppeteer (tools/puppet/) gives both players' recorded orders from there to --at; then our AI is started on the
defender's team and the attacker's recorded orders go on. First printed: how far the position at the handover is from the record's. The
attacker does not answer what we do, so only the attack is judged, never the game.

    python -I tools/attack.py <out> <replay id> --defend <team> --at 5:00 --to 8:00 [--ai Anarva:stable] [--demo <.sdfz>]
    python -I tools/attack.py <out> --report        the report again, from the game played
"""
import argparse
import json
import math
import os
import re
import shutil
import sqlite3
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from puppet import script, setup_of  # noqa: E402
from run_match import BAR_DATA, ENGINE, seed_widgets  # noqa: E402

ROOT = os.path.dirname(HERE)
FPS = 30


def frames(s):
    m, _, sec = s.partition(":")
    return (int(m) * 60 + int(sec or 0)) * FPS


def deep():
    return sqlite3.connect(f"file:{os.path.join(ROOT, 'runs', 'replays_deep.db')}?mode=ro", uri=True, timeout=900)  # a capture may be writing


def recorded(db, rid, team, f):
    """What the player had finished and alive at frame f: {kind: n}"""
    return dict(db.execute("select def,count(*) from d_unit where replay_id=? and team=? and done_f<=? and "
                           "(died_f is null or died_f<=0 or died_f>?) group by def", (rid, team, f, f)))


def facings(orders, units):
    """Which way each building was turned (0 south, 1 east, 2 north, 3 west), from the newest order to build at its place by
    the time it was begun. The engine's `give` turns everything south: the attacker's Vehicle Plant, east in the record,
    opened onto his own Solars, held its first Construction Vehicle in the yard and made no Blitz again (18a2_7_d5).
    orders: (frame, x, z, facing) in order of time; units: as `placement`'s -> {u: facing}"""
    near = {}
    for f, x, z, face in orders:
        near.setdefault((round(x / 32), round(z / 32)), []).append((f, x, z, face))
    out = {}
    for u, d, t, born, done, died, x, z in units:
        if x is None:
            continue
        cx, cz = round(x / 32), round(z / 32)
        at = [o for i in (-1, 0, 1) for k in (-1, 0, 1) for o in near.get((cx + i, cz + k), [])
              if o[0] <= (born or 0) and abs(o[1] - x) <= 16 and abs(o[2] - z) <= 16]
        if at:
            out[u] = max(at, key=lambda o: o[0])[3]
    return out


def build_orders(db, rid):
    """Every recorded order to build at a place, queued or inserted: (frame, x, z, facing), for `facings`"""
    out = []
    for f, cmd, p in db.execute("select f,cmd,params from d_cmd where replay_id=? and (cmd like 'build:%' or cmd='INSERT') order by f", (rid,)):
        v = [float(n) for n in (p or "").split(",") if n]
        if cmd == "INSERT":
            v = v[3:] if len(v) > 1 and v[1] < 0 else []
        if len(v) == 4:
            out.append((f, v[0], v[2], int(v[3]) % 4))
    return out


def placement(units, places, f, turned={}):
    """The recorded board at frame f (`up`: still going up then), for the widget to set: `<team> <def> <nth> <x> <z> <health> <facing> [still]` for each finished unit alive then
    (nth: how many of its kind its team had begun before it, the name its orders carry) and `births <team> <def> <n>`.
    units: (u, def, team, born_f, done_f, died_f, x, z) in order of birth; places: {u: (x, z, health of 1, stands still the
    next 10 s)} at f"""
    n, lines = {}, []
    for u, d, t, born, done, died, x, z in units:
        if t is None or not d or (born or 0) > f:
            continue
        k = n.get((t, d), 0)
        n[t, d] = k + 1
        if done is not None and done <= f and not (died and 0 < died <= f):  # a starting Commander's is 0
            px, pz, hp, still = places.get(u, (x, z, 1, False))
            lines.append(f"{t} {d} {k} {px:.0f} {pz:.0f} {hp:.3f} {turned.get(u, 0)}{' still' if still else ''}")
        elif not (died and 0 < died <= f):
            lines.append(f"up {t} {d} {k} {x:.0f} {z:.0f}")
    return lines + [f"births {t} {d} {k}" for (t, d), k in n.items()]


WRECK = 32000  # a wreck's number in an order is this and its feature id (Recoil: ids from maxUnits up)
AT_ONE = ("ATTACK", "GUARD", "REPAIR", "RECLAIM", "RESURRECT", "CAPTURE", "DGUN", "MANUALFIRE", "LOAD_UNITS", "34923")


class Names:
    """What the record calls a unit, by the number the engine gave it: `<team> <def> <nth>`, the name the puppet knows it by.
    units: as `placement`'s, each with its engine number; feats: (feature id, def, x, z, born_f, gone_f)"""

    def __init__(self, units, feats=()):
        self.of, self.by, self.feats, n = {}, {}, {}, {}
        for u, uid, d, t, born in units:
            if t is None or not d:
                continue
            k = n.get((t, d), 0)
            n[t, d] = k + 1
            self.of[u] = (t, d, k)
            self.by.setdefault(uid, []).append((born or 0, u))
        for i, d, x, z, born, gone in feats:
            self.feats.setdefault(i, []).append((born or 0, gone or 1e9, d, x, z))

    def target(self, i, f):
        """An order's target: a unit (`@team:def:nth`, the last begun with that number by then) or a wreck (`%def:x:z`)"""
        u = next((u for b, u in reversed(self.by.get(i, [])) if b <= f), None)
        if u is not None:
            return "@%d:%s:%d" % self.of[u]
        return next(("%%%s:%.0f:%.0f" % (d, x, z) for b, g, d, x, z in self.feats.get(i - WRECK, []) if b <= f <= g), None)


def raw(names, f, cmd, params, opt):
    """One recorded order in the puppet's words, or None when its target has no name"""
    q = [p for p in (params or "").split(",") if p != ""]
    if cmd.startswith("build:"):
        q += ["0"] * (4 - len(q))
        return f"build {opt} {cmd[6:]} {q[0]} {q[2]} {q[3]}"
    if q and (len(q) in (1, 5)) and cmd in AT_ONE:
        q[0] = names.target(int(float(q[0])), f)
        if q[0] is None:
            return None
    return " ".join([f"x {opt} {cmd}", *q])


def standing(names, f, queue):
    """A unit's queue as the record has it (`build:armllt(3664,237.1,3568,1|0);GUARD(15865|16)`), given anew: the first in
    place of what it does, the rest behind it; an empty one is a stop"""
    out = []
    for m in re.finditer(r"([\w:]+)\(([^|)]*)\|\d+\)", queue or ""):
        o = raw(names, f, m[1], m[2], 32 if out else 0)
        if o:
            out.append(o)
    return out or ["x 0 STOP"]


def orders(names, cmds, queue_at, labs, f0):
    """The recorded orders from the first board on, `<f> <team> <def> <nth> <order>`. cmds: (f, u, cmd, params, opts).
    A `REMOVE` names orders by numbers the engine gave them there, others here: the unit's queue after it is given instead
    (queue_at(u, f)); a lab's is left out, its queue can't be given anew. Returns the lines and what was left out"""
    lines, out = [], {}
    for f, u, cmd, params, opt in cmds:
        if u not in names.of or f <= f0:
            continue
        head, o = "%d %d %s %d" % (f, *names.of[u]), None
        if cmd == "REMOVE":
            if u not in labs:
                lines += [f"{head} {o}" for o in standing(names, f, queue_at(u, f))]
                continue
        elif cmd == "INSERT":
            q = params.split(",")
            if len(q) >= 3 and float(q[0]) >= 0 and (opt or 0) & 128:
                k, inner = int(float(q[1])), ",".join(q[3:])
                kind = names.kinds.get(-k) if k < 0 else ONE.get(k, str(k))
                o = kind and raw(names, f, f"build:{kind}" if k < 0 else kind, inner, 0)
                if o:
                    what, _, rest = o.partition(" ")
                    o = f"insert {int(float(q[0]))} {what} {rest.partition(' ')[2]}"
        else:
            o = raw(names, f, cmd, params, opt or 0)
        if o:
            lines.append(f"{head} {o}")
        else:
            out[cmd] = out.get(cmd, 0) + 1
    return lines, out


ONE = {10: "MOVE", 16: "FIGHT", 20: "ATTACK", 25: "GUARD", 40: "REPAIR", 90: "RECLAIM", 125: "RESURRECT", 105: "MANUALFIRE"}


def kinds(db, rid):
    """An order put into a queue names a building only by the engine's number of its kind: read off the building its team
    began on that spot after it"""
    out = {}
    for f, p in db.execute("select f,params from d_cmd where replay_id=? and cmd='INSERT'", (rid,)):
        q = p.split(",")
        k = -int(float(q[1])) if len(q) > 5 else 0
        if k > 0 and k not in out:
            r = db.execute("select def from d_unit where replay_id=? and born_f>=? and abs(x-?)<=24 and abs(z-?)<=24 order by born_f limit 1",
                           (rid, f, float(q[3]), float(q[5]))).fetchone()
            if r:
                out[k] = r[0]
    return out


# d_state's settings and the order that sets each, with what a unit is made with
SET = (("fire", "FIRE_STATE", 2), ("move", "MOVE_STATE", 1), ("rep", "REPEAT", 0), ("cloak", "37382", 0))


def begin(db, rid, names, alive, labs, queue_at, f0):
    """What each unit was doing at the first board: its settings, its queue, a lab's rally. Given a second after it is placed"""
    lines = []
    for u in alive:
        head = "%d %d %s %d" % (f0 + 30, *names.of[u])
        had = db.execute("select fire,move,rep,cloak from d_state where replay_id=? and u=? and f<=? order by f desc limit 1", (rid, u, f0)).fetchone()
        lines += [f"{head} x 0 {cmd} {v}" for (_, cmd, made), v in zip(SET, had or ()) if v is not None and v != made]
        if u not in labs:
            lines += [f"{head} {o}" for o in standing(names, f0, queue_at(u, f0))]
            continue
        # a lab: shift would make five of each, and nothing stops it; its rally is the last way it was sent
        lines += [f"{head} {raw(names, f0, m[1], m[2], 0)}" for m in re.finditer(r"(build:\w+)\(([^|)]*)\|\d+\)", queue_at(u, f0) or "")]
        rally = []
        for cmd, p, o in db.execute("select cmd,params,opts from d_cmd where replay_id=? and u=? and f<=? and cmd in "
                                    "('MOVE','FIGHT','PATROL') order by f,rowid", (rid, u, f0)):
            rally = (rally if (o or 0) & 32 else []) + [raw(names, f0, cmd, p, o or 0)]
        lines += [f"{head} {o}" for o in rally]
    return lines


def drift(ours, theirs, cost):
    """(metal that differs, metal in the record): kinds held in other numbers, by their metal"""
    kinds = set(ours) | set(theirs)
    return (sum(abs(ours.get(k, 0) - theirs.get(k, 0)) * cost.get(k, 0) for k in kinds),
            sum(n * cost.get(k, 0) for k, n in theirs.items()))


def positions(text):
    """The widget's [PUPPET-AT] lines: [(frame, team, {kind: n})]"""
    return [(int(m[1]), int(m[2]), {k: int(n) for k, n in re.findall(r"(\w+)=(\d+)", m[3])})
            for m in re.finditer(r"\[PUPPET-AT\] f=(\d+) team=(\d+) metal=\S+ energy=\S+ ?(.*)", text)]


def seated(text, ai):
    """Our AI, and no other, took the team: the null AI kept the seat in two runs and was read as ours (57d1_s8, 18a2_s7)"""
    m = re.search(r"\[PUPPET-SEATED\] f=\d+ team=\d+ by (\S+)", text)
    return bool(m) and m[1] == ai.split(":")[0]


def killed(text, team, a, b):
    """Metal of the other side's a team of the game killed between two frames (the harness's own count, each minute)"""
    at = {int(m[1]): float(m[2]) for m in
          re.finditer(r"\[HARNESS\] stats f=(\d+) \S+ team=%d .*?killed_m=([\d.]+)" % team, text)}
    upto = lambda f: max(((k, v) for k, v in at.items() if k <= f), default=(0, 0.0))
    return upto(b)[1] - upto(a)[1]


def was_killed(db, rid, team, a, b, cost):
    """Metal of a team's finished units the other side killed in the record between two frames"""
    return sum(cost.get(k, 0) for k, in db.execute(
        "select def from d_unit where replay_id=? and team=? and done_f>0 and died_f>? and died_f<=? and killer_team is not null "
        "and killer_team not in (-1,?)", (rid, team, a, b, team)))


def freezes(lines):
    """The frames at which the engine's watchdog found the game hung (30 s without a frame), each with how often. The AI
    computes inside the engine's frame, so a game that hangs once it is seated hangs in our code: tacnuke_a (2026-12-22)
    hung 10 times between 24:52 and 25:19, ran out of its time and printed no result at all"""
    out = {}
    for l in lines:
        m = "Hang detection triggered" in l and re.search(r"\[f=(-?\d+)\]", l)
        if m:
            out[int(m[1])] = out.get(int(m[1]), 0) + 1
    return out


def report(out):
    s = json.load(open(os.path.join(out, "attack.json"), encoding="utf-8"))
    db = deep()
    cost = {k: v or 0 for k, v in db.execute("select name,cost_m from unitdefs")}
    text = open(os.path.join(out, "infolog.txt"), encoding="utf-8", errors="replace").read()
    at, us = positions(text), s["defend"]
    for f, n in sorted(freezes(text.splitlines()).items()):
        print(f"FROZEN at {f // 1800}:{f // 30 % 60:02} (f={f}): the engine's 30 s hang alarm went off {n} time(s)")
    if not seated(text, s["ai"]):
        return print("our AI never took the team: nothing to judge")
    first = min(f for f, _, _ in at)
    for f, t, own in at:
        if f == first:
            want = recorded(db, s["replay"], t, f)
            d, whole = drift(own, want, cost)
            off = sorted((k for k in set(own) | set(want) if own.get(k, 0) != want.get(k, 0)),
                         key=lambda k: -abs(own.get(k, 0) - want.get(k, 0)) * cost.get(k, 0))[:6]
            print(f"team {t} ({'ours' if t == us else 'attacker'}) at the handover: {d:.0f} of {whole:.0f} metal differs from the record"
                  + "".join(f", {k} {own.get(k, 0)} for {want.get(k, 0)}" for k in off))
    them = next(t for _, t, _ in at if t != us)
    print("  to    | Anarva: lost, killed, extractors, Commander | the player who stood there")
    mex = lambda own: sum(n for k, n in own.items() if re.search(r"mex|moho|mext", k))
    com = lambda own: "alive" if any(k.endswith("com") for k in own) else "DEAD"
    for f, t, own in at:
        if t == us and f > s["at"] and f % 1800 == 0:
            rec = recorded(db, s["replay"], us, f)
            print(f"  {f // 1800:2d}:{f // 30 % 60:02d} | {killed(text, them, s['at'], f):6.0f} {killed(text, us, s['at'], f):6.0f} {mex(own):4d}  {com(own):5s} | "
                  f"{was_killed(db, s['replay'], us, s['at'], f, cost):6.0f} {was_killed(db, s['replay'], them, s['at'], f, cost):6.0f} {mex(rec):4d}  {com(rec)}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out")
    ap.add_argument("replay", nargs="?")
    ap.add_argument("--defend", type=int)
    ap.add_argument("--at")
    ap.add_argument("--to")
    ap.add_argument("--lead", type=int, default=60, help="seconds before --at the board is set (in tens)")
    ap.add_argument("--ai", default="Anarva:stable")
    ap.add_argument("--demo")
    ap.add_argument("--report", action="store_true")
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    if a.report:
        return report(out)
    db = deep()
    rid = db.execute("select replay_id from d_meta where replay_id like ?", (a.replay + "%",)).fetchone()[0]
    at, to, us = frames(a.at), frames(a.to), a.defend
    start = {t: (x, z) for t, x, z in db.execute("select team,x,z from d_start where replay_id=? and (x>0 or z>0)", (rid,))}
    them = next(t for t in start if t != us)
    com = dict(db.execute("select team,def from d_unit where replay_id=? and def like '%com' order by born_f desc", (rid,)))
    side = lambda d: "Cortex" if d.startswith("cor") else "Legion" if d.startswith("leg") else "Armada"
    ally, boxes = setup_of(a.demo) if a.demo else ({}, {})
    teams = [(t, ally.get(t, t), side(com[t]), start[t], "null") for t in (them, us)]
    os.makedirs(out, exist_ok=True)
    for d in ("harness", "puppet"):
        shutil.copytree(os.path.join(HERE, d), out, dirs_exist_ok=True)
    first = max(0, at - a.lead * FPS)
    units = db.execute("select u,def,team,born_f,done_f,died_f,x,z from d_unit where replay_id=? order by born_f,u", (rid,)).fetchall()
    names = Names(db.execute("select u,uid,def,team,born_f from d_unit where replay_id=? order by born_f,u", (rid,)).fetchall(),
                  db.execute("select fid,def,x,z,born_f,gone_f from d_feat where replay_id=?", (rid,)).fetchall())
    names.kinds = kinds(db, rid)
    labs = {u for u, in db.execute("select u from d_unit where replay_id=? and def in (select name from unitdefs where factory=1)", (rid,))}
    queue_at = lambda u, f: (db.execute("select queue from d_queue where replay_id=? and u=? and f<=? order by f desc limit 1",
                                        (rid, u, f)).fetchone() or ("",))[0]
    alive = [u for u, d, t, born, done, died, x, z in units
             if u in names.of and done is not None and done <= first and not (died and 0 < died <= first)]
    lines = begin(db, rid, names, alive, labs, queue_at, first)
    # a queue after a `REMOVE` is read a second later: the record's line of it comes with its next look
    then, left_out = orders(names, db.execute("select f,u,cmd,params,opts from d_cmd where replay_id=? and f>? and f<=? order by f,rowid",
                                              (rid, first, to)).fetchall(), lambda u, f: queue_at(u, f + 30), labs, first)
    with open(os.path.join(out, "LuaUI", "puppet_orders.txt"), "w") as f:
        f.write("\n".join(lines + then) + "\n")
    print(f"set at {first // 1800}:{first // 30 % 60:02d}: {len(alive)} units, {len(lines)} standing orders; {len(then)} recorded orders after, left out {left_out}")
    turned = facings(build_orders(db, rid), units)
    # the board is set to the record again every 10 s (each minute was too seldom: a Commander
    # whose player dodged fire at 9:20 died here, ea25_11_v) and 150 frames before our AI sits down (`set_position` in the widget)
    with open(os.path.join(out, "LuaUI", "puppet_position.txt"), "w") as f:
        for b in [*range(max(first, 60), at - 299, 300), at - 150]:
            f0 = db.execute("select max(f) from d_pos where replay_id=? and f<=?", (rid, b)).fetchone()[0]
            then = {u: (x, z) for u, x, z in db.execute("select u,x,z from d_pos where replay_id=? and f=?", (rid, f0 + 300))}
            places = {u: (x, z, hp, math.dist((x, z), then.get(u, (1e9, 0))) < 16) for u, x, z, hp in
                      db.execute("select u,x,z,hp from d_pos where replay_id=? and f=?", (rid, f0))}
            f.write(f"at {b}\n" + "\n".join(placement(units, places, b, turned)) + "\n")
            for t in (them, us):
                f.write("stores %d %.0f %.0f\n" % (t, *db.execute(
                    "select m_cur,e_cur from d_res where replay_id=? and team=? and f<=? order by f desc limit 1",
                    (rid, t, at if b == at - 150 else b)).fetchone()))
            if b != max(first, 60):
                continue
            # only at the first board: what the game before it left lying, and the missiles in store
            for d, x, z in db.execute("select def,x,z from d_feat where replay_id=? and born_f>0 and born_f<=? and (gone_f is null or gone_f>?) "
                                      "and (def like '%\\_dead' escape '\\' or def like '%\\_heap' escape '\\')", (rid, b, b)):
                f.write(f"wreck {d} {x:.0f} {z:.0f}\n")
            for u in alive:
                n = db.execute("select stock from d_state where replay_id=? and u=? and f<=? order by f desc limit 1", (rid, u, b)).fetchone()
                if n and n[0]:
                    f.write("loaded %d %s %d %d\n" % (*names.of[u], n[0]))
    with open(os.path.join(out, "springsettings.cfg"), "a") as f:
        f.write(f"HarnessMaxFrames = {to}\nUserWidgetMemoryLimits = 0\nPuppetTeams = {them},{us}\n"
                f"PuppetHandover = {at}:{us}:{a.ai}\n")
    seed_widgets(out)
    cfg = os.path.join(out, "LuaUI", "Config", "BYAR.lua")
    text = open(cfg, encoding="utf-8").read()
    if '["Puppet"] = 1' not in text:
        text = text.replace('["Puppet"] = 0,', "").replace('["AI Test Harness"] = 1,', '["AI Test Harness"] = 1,\n\t\t["Puppet"] = 1,')
        open(cfg, "w", encoding="utf-8").write(text)
    path = os.path.join(out, "script.txt")
    name = db.execute("select name from d_map where replay_id=?", (rid,)).fetchone()[0]
    open(path, "w").write(script(name, teams, boxes))
    json.dump({"replay": rid, "defend": us, "at": at, "to": to, "ai": a.ai}, open(os.path.join(out, "attack.json"), "w"))
    with open(os.path.join(out, "stdout.txt"), "w") as log:
        p = subprocess.run([ENGINE, "--write-dir", out, path], env=dict(os.environ, SPRING_DATADIR=BAR_DATA, ANV_TAPE="0", ANV_TAPE_TEAMS=str(us)), stdout=log,
                           stderr=subprocess.STDOUT, cwd=out, creationflags=getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0))
    print(f"exit={p.returncode} -> {out}")
    report(out)


if __name__ == "__main__":
    main()

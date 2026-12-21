"""A real player's recorded game as our in-memory opponent: their orders, frame by frame, into the world model, against
our Brain (owner, 2026-12-20, issue #152: "You must replay the game against Liduric where you were destroyed by Shivas in
your memory until you defeat him").

  python -I tools/recorded_foe.py <replay id> <their team> <out dir> [--tape runs/<run>/g00/tape_0.txt]

Without --tape only orders.txt is written: enough for a real engine game (tools/puppet.py, tools/night_suite.py).

Writes <out dir>/orders.txt (their side's orders, `examples/world_check.rs`'s format, their team renumbered 1) and
<out dir>/tape_0.txt (the map's tape from one of our real games on the same map and version, its setup set so team 0
is ours, in the start box we had, and team 1 is theirs, in theirs). Then:

  play.exe <out dir>/tape_0.txt runs/sim/<name> --teams 2 --minutes M --recorded <out dir>/orders.txt

Their orders are played as given: a unit is named by its team, kind and how many of that kind were begun before it, so a
unit the world never built (their economy fell behind the record, or we killed the builder) takes no orders, and the ones
after it shift. An order at one of our units (attack, reclaim, guard) is set at where that unit stood at that second in the
record: our units in memory are not the recorded ones. What they would have done differently against another game of ours
is not in the record: they do not answer us.
"""
import pathlib, re, sqlite3, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from world_gate import WHAT  # noqa: E402  (the order words the world takes)


def main():
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    rid, them, out = a[0], int(a[1]), pathlib.Path(a[2])
    tape = sys.argv[sys.argv.index("--tape") + 1] if "--tape" in sys.argv else None
    db = sqlite3.connect(ROOT / "runs" / "replays_deep.db")
    out.mkdir(parents=True, exist_ok=True)
    name, uid, n = {}, {}, {}
    for u, i, d, t, b in db.execute("select u,uid,def,team,born_f from d_unit where replay_id=? order by born_f,u", (rid,)):
        if t is None or not d:
            continue
        k = name[u] = (t, d, n.get((t, d), 0))
        n[t, d] = k[2] + 1
        uid.setdefault(str(i), []).append((b or 0, u))

    def who(i, f):  # an engine id is used again after a death: the last one begun by then
        return next((u for b, u in reversed(uid.get(i, [])) if b <= f), None)

    def at(u, f):  # where a unit stood at frame f, the record's nearest second
        r = db.execute("select x,z from d_pos where replay_id=? and u=? order by abs(f-?) limit 1", (rid, u, f)).fetchone()
        return r

    # `--both`: our own recorded orders too, as team 0 (`examples/world_check.rs`: both sides' clicks into the world and no
    # AI, so whatever comes out apart from the record is the world model's own error, not the recorded player's lost
    # reactions). An order at a unit of either side then names that unit
    both = "--both" in sys.argv
    sides = [them] + [t for t in sorted({k[0] for k in name.values()}) if t != them] if both else [them]
    as_ = lambda t: 1 if t == them else 0
    ref = lambda u: f"{as_(name[u][0])} {name[u][1]} {name[u][2]}"

    # a def number's kind, learnt from the record: the kind the team began within a footprint of the spot after the order
    kinds = {}

    def kind_at(k, x, z, f):
        r = db.execute("select def from d_unit where replay_id=? and team>=? and born_f>=? and abs(x-?)<=24 and abs(z-?)<=24 "
                       "order by born_f limit 1", (rid, 0, f, x, z)).fetchone()
        if r:
            kinds[k] = r[0]
        return r and r[0]
    com = next(u for u, k in name.items() if k[0] == them and k[1].endswith("com"))
    x, z = at(com, 0)
    lines = [f"start 1 {name[com][1]} {x} {z}"]
    for t in sides[1:]:
        c0 = next(u for u, k in name.items() if k[0] == t and k[1].endswith("com"))
        lines.append(f"start 0 {name[c0][1]} {at(c0, 0)[0]} {at(c0, 0)[1]}")
    skipped = {}
    for f, u, c, p, o in db.execute(f"select f,u,cmd,params,opts from d_cmd where replay_id=? and team in ({','.join('?' * len(sides))}) "
                                    "order by f,rowid", (rid, *sides)):
        if u not in name or name[u][0] not in sides:
            continue
        q, head, o = (p or "").split(","), f"{f} {ref(u)}", o or 0
        if c.startswith("build:"):
            q += ["0"] * (4 - len(q))
            lines.append(f"{head} build {o} {c[6:]} {q[0]} {q[2]} {q[3]}")
        elif c in ("MOVE", "FIGHT", "PATROL") and len(q) >= 3:
            lines.append(f"{head} {WHAT[c]} {o} {q[0]} {q[2]}")
        elif c == "REMOVE":
            lines.append(f"{head} remove {o} {' '.join(q)}")
        elif c == "WAIT":
            lines.append(f"{head} wait {o}")
        elif c == "IDLEMODE":
            lines.append(f"{head} idlemode {o}")
        elif c == "REPEAT":
            lines.append(f"{head} repeat {o} {q[0]}")
        elif c == "INSERT" and len(q) >= 4 and float(q[0]) >= 0:
            # an order put into the queue at a place: its own command id, options and params follow the place (`CMD_INSERT`,
            # Recoil `CCommandAI::ExecuteInsert`; a negative place counts from the end, not met yet)
            at_, k, inner = int(float(q[0])), int(float(q[1])), q[3:]
            if k < 0 and len(inner) >= 3:
                # a build: the record names its kind only by the engine's def number, which is the game's own order of
                # defs. Read from the record: the kind its team began on that spot after it (vritra1: 364, liduric1: 15)
                kind = kinds.get(k) or kind_at(k, float(inner[0]), float(inner[2]), f)
                if kind:
                    face = inner[3] if len(inner) > 3 else "0"
                    lines.append(f"{head} insert {at_} build {kind} {inner[0]} {inner[2]} {face}")
                else:
                    skipped["INSERT-build"] = skipped.get("INSERT-build", 0) + 1
            elif k == 10 and len(inner) >= 3:
                lines.append(f"{head} insert {at_} move {inner[0]} {inner[2]}")
            elif k == 40 and len(inner) == 1 and who(inner[0], f) is not None and name[who(inner[0], f)][0] == name[u][0]:
                lines.append(f"{head} insert {at_} repair {ref(who(inner[0], f))}")
            else:
                skipped["INSERT"] = skipped.get("INSERT", 0) + 1
        elif c in WHAT and len(q) == 1 and who(q[0], f) is not None:
            v = who(q[0], f)
            if name[v][0] == name[u][0] or both:
                lines.append(f"{head} {WHAT[c]} {o} {ref(v)}")
            elif c in ("ATTACK",) and at(v, f):
                # one of ours: the place it stood, fought toward (our units in memory are other units)
                px, pz = at(v, f)
                lines.append(f"{head} fight {o} {px} {pz}")
            else:
                skipped[c] = skipped.get(c, 0) + 1
        elif not c.endswith("STATE") and c not in ("AUTOREPAIRLEVEL", "ONOFF"):
            skipped[c] = skipped.get(c, 0) + 1
    (out / "orders.txt").write_text("\n".join(lines) + "\n")
    # the map: the tape of a real game of ours on the same map and game version
    if tape is None:
        # orders only: a real engine game plays them (tools/puppet.py, tools/night_suite.py), the map is the engine's
        print(f"{len(lines) - 1} orders of team {them} -> {out / 'orders.txt'} (no --tape: no memory map); not carried: {skipped}")
        return
    # the setup the world and our brain read is the tape's own (`Game_getSetupScript`, `Play::new`): its start boxes are
    # swapped there when the record had the sides the other way round (theirs is team 1 in memory, in the box they stood in)
    ours = next(u for u, k in name.items() if k[0] != them and k[1].endswith("com"))
    theirs_left = x < at(ours, 0)[0]
    side = "Cortex" if name[com][1].startswith("cor") else "Legion" if name[com][1].startswith("leg") else "Armada"
    t = pathlib.Path(tape).read_text()
    k = t.index("Game_getSetupScript")
    a0 = t.index("\nK ", k) + 1
    a1 = t.index("\n", a0)
    script = t[a0:a1]
    left0 = re.search(r"\[allyteam0\]\\n\{\\nstartrectleft=([\d.]+)", script)
    if left0 and (float(left0.group(1)) < 0.5) == theirs_left:
        script = script.replace("[allyteam0]", "[allyteamX]").replace("[allyteam1]", "[allyteam0]").replace("[allyteamX]", "[allyteam1]")
    script = re.sub(r"(\[team1\]\\n\{\\n(?:[^\[]*?)side=)\w+", r"\g<1>" + side, script)
    (out / "tape_0.txt").write_text(t[:a0] + script + t[a1:])
    print(f"{len(lines) - 1} orders of team {them} ({side}, start {x:.0f},{z:.0f}) -> {out}; not carried: {skipped}")


if __name__ == "__main__":
    main()

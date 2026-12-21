"""The world gate: a real game's recorded orders played into the in-memory world with no AI, and what came of them compared.

Both sides' orders go in at the frames the engine took them (`runs/replays_deep.db`, d_cmd), so a building begun or finished
at another time, or never, is the world's own error: no Brain and no BARb decides anything here. Why: for weeks the same code
opened another way in memory than in the engine and no tool said so (docs/wiki/logs.md, *The world gate*).

  python -I tools/world_gate.py [<run> ...] [--to FRAME] [--exe PATH] [-v] [--units]

<run>: real games with a tape and a deep capture (default: every v1a run). Prints, per game and all together, how far each
building's start and its end lie from the real ones, and the ones only one of the two worlds has. --units also sets every
unit beside its real self each second (place, health, death) and both teams' stores. It measures; the bar to
refuse on is not set yet.
"""
import collections, pathlib, sqlite3, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
WHAT = {"MOVE": "move", "FIGHT": "fight", "PATROL": "patrol", "WAIT": "wait", "REMOVE": "remove", "GUARD": "guard",
        "REPAIR": "repair", "ATTACK": "attack", "RECLAIM": "reclaim"}


def opt(k, d):
    return sys.argv[sys.argv.index(k) + 1] if k in sys.argv else d


def orders(db, rid, last):
    """(the orders file's lines, {(team, def, nth): (born, done)} of the real game, orders this world can't take)"""
    name, uid, units, n = {}, {}, {}, collections.Counter()
    out, left = [], collections.Counter()
    for u, i, d, t, b, e in db.execute("select u,uid,def,team,born_f,done_f from d_unit where replay_id=? order by born_f,u", (rid,)):
        if t not in (0, 1) or not d:
            continue
        k = name[u] = (t, d, n[t, d])
        n[t, d] += 1
        uid.setdefault(str(i), []).append((b, k))
        if b:
            units[k] = (b, e)
    for u in (0, 1):
        x, z = db.execute("select x,z from d_pos where replay_id=? and u=? order by f limit 1", (rid, u)).fetchone()
        out.append(f"start {name[u][0]} {name[u][1]} {x} {z}")

    def who(i, f):  # an engine id is used again after a death: the last one begun by then
        return next((k for b, k in reversed(uid.get(i, [])) if b <= f), None)

    for f, u, c, p, o in db.execute("select f,u,cmd,params,opts from d_cmd where replay_id=? and f<=? order by f,rowid", (rid, last)):
        if u not in name:
            continue
        q, head = (p or "").split(","), f"{f} {' '.join(map(str, name[u]))}"
        o = o or 0
        if c.startswith("build:"):
            q += ["0"] * (4 - len(q))
            out.append(f"{head} build {o} {c[6:]} {q[0]} {q[2]} {q[3]}")
        elif c in ("MOVE", "FIGHT", "PATROL") and len(q) >= 3:
            out.append(f"{head} {WHAT[c]} {o} {q[0]} {q[2]}")
        elif c == "REMOVE":
            out.append(f"{head} remove {o} {' '.join(q)}")
        elif c == "WAIT":
            out.append(f"{head} wait {o}")
        elif c == "IDLEMODE":  # a plant given one passes it to its units, which then leave it by another way
            out.append(f"{head} idlemode {o}")
        elif c in WHAT and len(q) == 1 and who(q[0], f):
            out.append(f"{head} {WHAT[c]} {o} {' '.join(map(str, who(q[0], f)))}")
        elif not c.endswith("STATE") and c not in ("AUTOREPAIRLEVEL", "ONOFF", "IDLEMODE"):
            left[c] += 1
    return out, units, left, name


def units(db, rid, name, truth, tracks, last):
    """Every unit of both worlds, the same orders in: where each stands and its health, second by second, its death, and
    both teams' stores, the real game's (`d_pos`, `d_unit`, `d_res`) beside memory's. A unit is named on both sides by
    team, kind and how many of that kind were begun before it. Owner, 2026-12-21: "make memory match the real game
    exactly, every unit". The real hull is a share of the unit's health; memory's is its points, set against the real
    `hp_abs`."""
    ids, n = {}, collections.Counter()
    mdead, mres = {}, {}
    for l in truth:
        p = l.split()
        if not p:
            continue
        if p[0] == "born":
            k = int(p[2]), p[4], n[int(p[2]), p[4]]
            n[k[:2]] += 1
            ids[p[3]] = k
        elif p[0] == "dead" and p[3] in ids:
            mdead[ids[p[3]]] = (int(p[1]), p[8] if len(p) > 8 else "?")
        elif p[0] == "res":
            mres[int(p[1]), int(p[2])] = (float(p[3]), float(p[4]))
    mem = {}
    for l in tracks:
        p = l.split()
        if len(p) >= 8 and p[1] in ids:
            mem[int(p[0]), ids[p[1]]] = (float(p[2]), float(p[3]), float(p[6]), float(p[7]))
    err = collections.defaultdict(list)   # minute -> [(distance, team)]
    hp = collections.defaultdict(list)
    worst = collections.defaultdict(list)  # key -> distances
    parted = {}
    for f, u, x, z, h in db.execute("select f,u,x,z,hp_abs from d_pos where replay_id=? and f<=? and f%30=0", (rid, last)):
        k = name.get(u)
        m = mem.get((f, k)) if k else None
        if not m:
            continue
        d = ((m[0] - x) ** 2 + (m[1] - z) ** 2) ** .5
        err[f // 1800].append(d)
        if h is not None:
            hp[f // 1800].append(abs(m[2] - h))
        worst[k].append(d)
        # parted: more than 64 elmos (8 squares, a footprint of most buildings) apart: a display mark, not a decision
        if d > 64 and k not in parted:
            parted[k] = f
    q = lambda v: [round(sorted(v)[round(p * (len(v) - 1))]) for p in (.5, .9, 1)] if v else "-"
    print(f"  {rid}: units' place off (50/90/most elmos) and health off (50/90/most points), by minute:")
    for mnt in sorted(err):
        res = [(mres.get((mnt * 1800, t)), db.execute("select m_cur,e_cur from d_res where replay_id=? and team=? and f=?", (rid, t, mnt * 1800)).fetchone()) for t in (0, 1)]
        st = "; ".join(f"t{t} metal real {r[0]:.0f} memory {m[0]:.0f}, energy real {r[1]:.0f} memory {m[1]:.0f}" for t, (m, r) in enumerate(res) if m and r)
        print(f"    {mnt:2d}:00 n={len(err[mnt])} place {q(err[mnt])} health {q(hp[mnt])}; {st}")
    rdead = {}
    for u, f, kd in db.execute("select u,died_f,killer_def from d_unit where replay_id=? and died_f>0 and died_f<=?", (rid, last)):
        if u in name:
            rdead[name[u]] = (f, kd)
    both = [mdead[k][0] - rdead[k][0] for k in rdead if k in mdead]
    only_r = collections.Counter(k[1] for k in rdead if k not in mdead)
    only_m = collections.Counter(k[1] for k in mdead if k not in rdead and mdead[k][0] <= last)
    print(f"    deaths: {len(rdead)} real, {sum(1 for k in mdead if mdead[k][0] <= last)} memory, {len(both)} in both "
          f"(memory later by 50/90/most frames {q(both)}); real only {dict(only_r.most_common(12))}; memory only {dict(only_m.most_common(12))}")
    first = sorted(parted.items(), key=lambda x: x[1])[:15]
    print("    first parted (>64 elmos): " + ", ".join(f"t{k[0]} {k[1]}#{k[2]} {f // 1800}:{f % 1800 // 30:02d}" for k, f in first))


def main():
    runs, a = [], sys.argv[1:]
    while a:
        x = a.pop(0)
        if x in ("--to", "--exe"):
            a.pop(0)
        elif x in ("-h", "--help"):
            sys.exit(__doc__)
        elif not x.startswith("-"):
            runs.append(pathlib.Path(x).name)
    last = int(opt("--to", "3600"))
    exe = str(pathlib.Path(opt("--exe", ROOT / "core-rs/target/tools3/release/examples/world_check.exe")).resolve())
    db = sqlite3.connect(f"file:{(ROOT / 'runs/replays_deep.db').as_posix()}?mode=ro", uri=True)
    runs = runs or sorted(p.parents[1].name for p in ROOT.glob("runs/v1a*/g00/tape_0.txt"))
    q = lambda v: [sorted(v)[round(p * (len(v) - 1))] for p in (0, .1, .25, .5, .75, .9, 1)] if v else "-"
    B, D, only_r, only_m, total, undone = [], [], 0, 0, 0, 0
    for run in runs:
        if not db.execute("select 1 from d_cmd where replay_id=? limit 1", (f"ours-{run}",)).fetchone():
            print(f"{run}: no recorded orders")
            continue
        text, real, left, name = orders(db, f"ours-{run}", last)
        with tempfile.TemporaryDirectory() as tmp:
            o, t = pathlib.Path(tmp) / "orders.txt", pathlib.Path(tmp) / "truth.txt"
            o.write_text("\n".join(text) + "\n", encoding="utf8")
            tr = pathlib.Path(tmp) / "tracks.txt"
            r = subprocess.run([exe, str(ROOT / f"runs/{run}/g00/tape_0.txt"), str(o), str(t), str(last)] + ([str(tr)] if "--units" in sys.argv else []),
                               capture_output=True, text=True)
            if r.returncode:
                print(f"{run}: the world stopped: {r.stderr[-300:]}")
                continue
            lines = t.read_text(encoding="utf8").split("\n")
            if "--units" in sys.argv:
                units(db, f"ours-{run}", name, lines, tr.read_text(encoding="utf8").split("\n"), last)
        mem, ids, n = {}, {}, collections.Counter()
        for l in lines:
            p = l.split()
            if not p or int(p[1]) <= 0:
                continue
            if p[0] == "born":
                k = int(p[2]), p[4], n[int(p[2]), p[4]]
                n[k[:2]] += 1
                mem[k], ids[p[3]] = [int(p[1]), None], k
            elif p[0] == "done" and p[3] in ids:
                mem[ids[p[3]]][1] = int(p[1])
        b, d = [], []
        for k, (rb, rd) in sorted(real.items(), key=lambda x: x[1][0]):
            if rb > last:
                continue
            m = mem.pop(k, None)
            total += 1
            if m is None:
                only_r += 1
                print(f"  {run} {k[0]} {k[1]} #{k[2]}: real {rb}, never in memory") if "-v" in sys.argv else None
                continue
            b.append(m[0] - rb)
            if m[1] and rd and rd <= last:
                d.append(m[1] - m[0] - (rd - rb))
            elif rd and m[0] + rd - rb <= last:
                undone += 1  # finished in the real game, never in memory though its time was up: in no median
            if "-v" in sys.argv:
                print(f"  {run} {k[0]} {k[1]} #{k[2]}: start real {rb} memory {m[0]} ({m[0] - rb:+}), build real "
                      f"{rd - rb if rd else '-'} memory {m[1] - m[0] if m[1] else '-'}")
        only_m += len(mem)
        B += b
        D += d
        print(f"{run}: {len(b)} begun in both; start off {q(b)}, build time off {q(d)}; only memory {len(mem)}"
              f"{'; not played ' + str(dict(left)) if left else ''}; {r.stdout.strip()}")
    print(f"all (least, 10, 25, 50, 75, 90%, most): start off {q(B)}, build time off {q(D)}; "
          f"of {total} real ones {only_r} never begun in memory, {only_m} only there, "
          f"{undone} begun and finished in the real game, begun in memory and never finished")


if __name__ == "__main__":
    main()

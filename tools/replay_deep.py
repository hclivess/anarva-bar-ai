#!/usr/bin/env python3
"""
Deep replay data: ingest the analyzer widget's LuaUI/Config/replay_deep.tsv (every unit's life, every order, the whole
command queue as the player saw it, every unit state change, every damage and shot, positions with hp and who could see
them every second, the economy each second, the vision grids, wrecks, chat, pings, the engine's team stats and the unit
facts) into runs/replays_deep.db. The raw file is kept gzipped in runs/replay_deep/<id>.tsv.gz, so a schema change
re-ingests from it and no replay is played twice (owner, 2026-11-25).

  python tools/replay_deep.py ingest <replay_deep.tsv | .tsv.gz> --id <replay id>
  python tools/replay_deep.py reingest            # every kept .tsv.gz again (after a schema change)
  python tools/replay_deep.py redamage            # d_dmg alone, of every kept capture (412 games in 2.5 minutes)
  python tools/replay_deep.py status

Unit ids: the engine gives a dead unit's id to a later unit, so every table refers to a unit by `u`, its life (the
order of its creation in that replay), not by the engine id. `d_unit` has both.

Tables (all keyed by replay_id):
  unitdefs     name, cost_m, cost_e, buildtime, hp, speed, range, sight, radar, los, builder, buildpower, factory, armed,
               air, static, tl                            (shared by all replays: the game's unit facts)
  d_meta       replay_id, status, lines, ingested_at
  d_unit       u, uid, def, team, builder_u, x, z, born_f, being_built, done_f, died_f, killer_u, killer_def,
               killer_team, weapon, dx, dz
  d_given      f, u, old_team, new_team
  d_cmd        f, u, team, cmd, params, opts, player, source (player / lua / synced)
  d_queue      f, u, queue (cmd(params|opts);... the whole queue, shift-queued orders included; a factory's line is its
               production queue)
  d_state      f, u, fire, move, rep, cloak, onoff, traj, active, armored, stunned, cloaked, transporter_u, building_u,
               target, exp, mm, mu, em, eu, shield_on, shield, stock, stock_q, rp   (written when one changes)
  d_pos        f, u, x, z, hp, build, los, heading, vx, vz, hp_abs, y   (every second; los: 2 bits per ally team;
               v elmos per second: the speed the terrain, slope and orders actually gave)
  d_dmg        sec, att_u, vic_u, weapon, dmg, hits, para
  d_shot       f, u, weapon
  d_res        f, team, m_cur, m_sto, m_pull, m_inc, m_exp, m_share, e_cur, e_sto, e_pull, e_inc, e_exp, e_share, wind
  d_vision     f, ally, cell, cols, rows, grid   (0 none, 1 radar, 2 sight, 3 both, row by row)
  d_teamrules  f, team, kv
  d_teamstats  team, frame, kv (JSON of Spring.GetTeamStatsHistory)
  d_spot       x, z, metal
  d_start      team, x, z
  d_feat       fid, def, metal, energy, x, z, born_f, gone_f
  d_chat       f, player, text
  d_ping       f, player, kind, x, z, text
  d_map        name, size_x, size_z, checksum, gravity, wind_min, wind_max, tidal  (the map archive the playback used:
               a replay names its map, a later map version is another archive with another checksum)
  d_terrain    f, cell, cols, rows, heights, slopes, types  (every minute; comma lists row by row; slope per mille)
  d_ttype      type, name, hardness, tank, kbot, hover, ship   (speed factor per move class on that terrain)
  movedefs     unit, movedef, maxslope, depth, crush           (shared: the unit's move class)
  weapondefs   unit, weapon, range, reload, damage, aoe, velocity, heightmod, wtype, cylinder, edge   (shared)
"""
import argparse
import gzip
import json
import os
import sqlite3
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
DB = os.path.join(ROOT, "runs", "replays_deep.db")
KEEP = os.path.join(ROOT, "runs", "replay_deep")

SCHEMA = """
CREATE TABLE IF NOT EXISTS unitdefs (name TEXT PRIMARY KEY, cost_m REAL, cost_e REAL, buildtime REAL, hp REAL, speed REAL,
  range REAL, sight REAL, radar REAL, los REAL, builder INTEGER, buildpower REAL, factory INTEGER, armed INTEGER, air INTEGER,
  static INTEGER, tl INTEGER);
CREATE TABLE IF NOT EXISTS movedefs (unit TEXT PRIMARY KEY, movedef TEXT, maxslope REAL, depth REAL, crush REAL);
CREATE TABLE IF NOT EXISTS weapondefs (unit TEXT, weapon TEXT, range REAL, reload REAL, damage REAL, aoe REAL, velocity REAL,
  heightmod REAL, wtype TEXT, cylinder REAL, edge REAL, PRIMARY KEY (unit, weapon));
CREATE TABLE IF NOT EXISTS d_map (replay_id TEXT, name TEXT, size_x INTEGER, size_z INTEGER, checksum TEXT, gravity REAL,
  wind_min REAL, wind_max REAL, tidal REAL);
CREATE TABLE IF NOT EXISTS d_terrain (replay_id TEXT, f INTEGER, cell INTEGER, cols INTEGER, rows INTEGER, heights TEXT,
  slopes TEXT, types TEXT);
CREATE TABLE IF NOT EXISTS d_ttype (replay_id TEXT, type INTEGER, name TEXT, hardness REAL, tank REAL, kbot REAL, hover REAL,
  ship REAL);
CREATE TABLE IF NOT EXISTS d_meta (replay_id TEXT PRIMARY KEY, status TEXT, lines INTEGER, ingested_at REAL);
CREATE TABLE IF NOT EXISTS d_unit (replay_id TEXT, u INTEGER, uid INTEGER, def TEXT, team INTEGER, builder_u INTEGER,
  x INTEGER, z INTEGER, born_f INTEGER, being_built INTEGER, done_f INTEGER, died_f INTEGER, killer_u INTEGER,
  killer_def TEXT, killer_team INTEGER, weapon TEXT, dx INTEGER, dz INTEGER);
CREATE TABLE IF NOT EXISTS d_given (replay_id TEXT, f INTEGER, u INTEGER, old_team INTEGER, new_team INTEGER);
CREATE TABLE IF NOT EXISTS d_cmd (replay_id TEXT, f INTEGER, u INTEGER, team INTEGER, cmd TEXT, params TEXT, opts INTEGER,
  player INTEGER, source TEXT);
CREATE TABLE IF NOT EXISTS d_queue (replay_id TEXT, f INTEGER, u INTEGER, queue TEXT);
CREATE TABLE IF NOT EXISTS d_state (replay_id TEXT, f INTEGER, u INTEGER, fire INTEGER, move INTEGER, rep INTEGER,
  cloak INTEGER, onoff INTEGER, traj INTEGER, active INTEGER, armored INTEGER, stunned INTEGER, cloaked INTEGER,
  transporter_u INTEGER, building_u INTEGER, target TEXT, exp REAL, mm REAL, mu REAL, em REAL, eu REAL, shield_on INTEGER,
  shield REAL, stock INTEGER, stock_q INTEGER, rp TEXT);
CREATE TABLE IF NOT EXISTS d_pos (replay_id TEXT, f INTEGER, u INTEGER, x INTEGER, z INTEGER, hp REAL, build REAL,
  los INTEGER, heading INTEGER, vx REAL, vz REAL, hp_abs INTEGER, y INTEGER);
CREATE TABLE IF NOT EXISTS d_dmg (replay_id TEXT, sec INTEGER, att_u INTEGER, vic_u INTEGER, weapon TEXT, dmg REAL,
  hits INTEGER, para REAL);
CREATE TABLE IF NOT EXISTS d_shot (replay_id TEXT, f INTEGER, u INTEGER, weapon TEXT);
CREATE TABLE IF NOT EXISTS d_res (replay_id TEXT, f INTEGER, team INTEGER, m_cur REAL, m_sto REAL, m_pull REAL, m_inc REAL,
  m_exp REAL, m_share REAL, e_cur REAL, e_sto REAL, e_pull REAL, e_inc REAL, e_exp REAL, e_share REAL, wind REAL);
CREATE TABLE IF NOT EXISTS d_vision (replay_id TEXT, f INTEGER, ally INTEGER, cell INTEGER, cols INTEGER, rows INTEGER,
  grid TEXT);
CREATE TABLE IF NOT EXISTS d_teamrules (replay_id TEXT, f INTEGER, team INTEGER, kv TEXT);
CREATE TABLE IF NOT EXISTS d_teamstats (replay_id TEXT, team INTEGER, frame INTEGER, kv TEXT);
CREATE TABLE IF NOT EXISTS d_spot (replay_id TEXT, x INTEGER, z INTEGER, metal REAL);
CREATE TABLE IF NOT EXISTS d_start (replay_id TEXT, team INTEGER, x INTEGER, z INTEGER);
CREATE TABLE IF NOT EXISTS d_feat (replay_id TEXT, fid INTEGER, def TEXT, metal REAL, energy REAL, x INTEGER, z INTEGER,
  born_f INTEGER, gone_f INTEGER);
CREATE TABLE IF NOT EXISTS d_chat (replay_id TEXT, f INTEGER, player INTEGER, text TEXT);
CREATE TABLE IF NOT EXISTS d_ping (replay_id TEXT, f INTEGER, player INTEGER, kind TEXT, x INTEGER, z INTEGER, text TEXT);
CREATE INDEX IF NOT EXISTS d_unit_r ON d_unit(replay_id, u);
CREATE INDEX IF NOT EXISTS d_unit_t ON d_unit(replay_id, team, def);
CREATE INDEX IF NOT EXISTS d_cmd_r ON d_cmd(replay_id, u, f);
CREATE INDEX IF NOT EXISTS d_queue_r ON d_queue(replay_id, u, f);
CREATE INDEX IF NOT EXISTS d_state_r ON d_state(replay_id, u, f);
CREATE INDEX IF NOT EXISTS d_pos_r ON d_pos(replay_id, f);
CREATE INDEX IF NOT EXISTS d_pos_u ON d_pos(replay_id, u, f);
CREATE INDEX IF NOT EXISTS d_dmg_r ON d_dmg(replay_id, sec);
CREATE INDEX IF NOT EXISTS d_shot_r ON d_shot(replay_id, u);
CREATE INDEX IF NOT EXISTS d_res_r ON d_res(replay_id, team, f);
CREATE INDEX IF NOT EXISTS d_vision_r ON d_vision(replay_id, ally, f);
"""

PER_REPLAY = ("d_meta", "d_unit", "d_given", "d_cmd", "d_queue", "d_state", "d_pos", "d_dmg", "d_shot", "d_res", "d_vision",
              "d_teamrules", "d_teamstats", "d_spot", "d_start", "d_feat", "d_chat", "d_ping", "d_map", "d_terrain", "d_ttype")


def connect(path=DB):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    db = sqlite3.connect(path)
    db.executescript(SCHEMA)
    return db


def _i(v):
    try:
        return int(float(v))
    except (TypeError, ValueError):
        return None


def _f(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return None


def _kv(text):
    d = {}
    for part in text.split(" "):
        if "=" in part:
            k, v = part.split("=", 1)
            d[k] = v
    return d


def _open(path):
    return gzip.open(path, "rt", encoding="utf-8", errors="replace") if path.endswith(".gz") else \
        open(path, encoding="utf-8", errors="replace")


def ingest(db, rid, path, only_damage=False):
    """Parse one replay_deep.tsv into the tables (replacing earlier rows of that replay). Returns the line count.
    `only_damage` redoes d_dmg alone, from the same lives, and leaves every other table as it is."""
    for t in (("d_dmg",) if only_damage else PER_REPLAY):
        db.execute(f"DELETE FROM {t} WHERE replay_id=?", (rid,))
    life = {}        # engine id -> current life
    gone = {}        # engine id -> (its last life that ended, the second it ended in)
    units = {}       # life -> row dict
    feats = {}
    rows = {t: [] for t in PER_REPLAY}
    defs, mdefs, wdefs = [], [], []
    errs = {}
    n = 0

    def L(uid):
        return life.get(_i(uid)) if uid not in (None, "-", "-1") else None

    def held(uid, sec):
        """The life that held an engine id in second `sec`. The widget writes a second's damage once the second is over,
        after the deaths in it: read by the lives of that moment, all damage of a unit's last second lost its victim, the
        killing shot always (2026-12-23: 167,354 of 941,259 rows; dead Ticks showed 0.31 of their health taken)."""
        last = gone.get(_i(uid)) if uid not in (None, "-", "-1") else None
        return last[0] if last and sec <= last[1] else L(uid)

    with _open(path) as fh:
        for line in fh:
            n += 1
            p = line.rstrip("\n").split("\t")
            k = p[0]
            if only_damage and k not in ("U", "D", "H"):
                continue
            try:
                if k == "P":
                    rows["d_pos"].append((rid, _i(p[1]), L(p[2]), _i(p[3]), _i(p[4]), _f(p[5]), _f(p[6]), _i(p[7]),
                                          _i(p[8]) if len(p) > 8 else None, _f(p[9]) if len(p) > 9 else None,
                                          _f(p[10]) if len(p) > 10 else None, _i(p[11]) if len(p) > 11 else None,
                                          _i(p[12]) if len(p) > 12 else None))
                elif k == "U":
                    uid = _i(p[2])
                    u = len(units)
                    builder = L(p[5])
                    life[uid] = u
                    units[u] = dict(uid=uid, def_=p[3], team=_i(p[4]), builder=builder, x=_i(p[6]), z=_i(p[7]),
                                    born=_i(p[1]), bb=_i(p[8]), done=None, died=None, ku=None, kdef=None, kteam=None,
                                    weapon=None, dx=None, dz=None)
                elif k == "F":
                    u = L(p[2])
                    if u is not None:
                        units[u]["done"] = _i(p[1])
                elif k == "D":
                    u = L(p[2])
                    if u is not None:
                        r = units[u]
                        r.update(died=_i(p[1]), ku=L(p[3]), kdef=None if p[4] == "-" else p[4], kteam=_i(p[5]),
                                 weapon=None if p[6] == "-" else p[6], dx=_i(p[7]), dz=_i(p[8]))
                        life.pop(_i(p[2]), None)
                        gone[_i(p[2])] = (u, _i(p[1]) // 30)
                elif k == "G" and len(p) <= 5:
                    u = L(p[2])
                    rows["d_given"].append((rid, _i(p[1]), u, _i(p[3]), _i(p[4])))
                    if u is not None:
                        units[u]["team"] = _i(p[4]) if units[u]["team"] is None else units[u]["team"]
                elif k == "C":
                    # source: player (network orders reach UnitCommand as fromSynced, SelectedUnitsHandler.cpp 791),
                    # lua or engine; the first test capture wrote the player's orders as "synced"
                    src = p[8]
                    if src == "synced":
                        src = "player" if (_i(p[7]) if _i(p[7]) is not None else -1) >= 0 else "engine"
                    rows["d_cmd"].append((rid, _i(p[1]), L(p[2]), _i(p[3]), p[4], p[5], _i(p[6]), _i(p[7]), src))
                elif k == "Q":
                    rows["d_queue"].append((rid, _i(p[1]), L(p[2]), p[3] if len(p) > 3 else ""))
                elif k == "S":
                    d = _kv(p[3])
                    sh = d.get("shield", "0:0").split(":")
                    st = d.get("stock", "-:-").split(":")
                    rp = " ".join(x for x in p[3].split(" ") if x.startswith("rp:"))
                    rows["d_state"].append((rid, _i(p[1]), L(p[2]), _i(d.get("fire")), _i(d.get("move")), _i(d.get("repeat")),
                                            _i(d.get("cloak")), _i(d.get("onoff")), _i(d.get("traj")), _i(d.get("active")),
                                            _i(d.get("armored")), _i(d.get("stunned")), _i(d.get("cloaked")),
                                            L(d.get("transporter")), L(d.get("building")), d.get("target"),
                                            _f(d.get("exp")), _f(d.get("mm")), _f(d.get("mu")), _f(d.get("em")), _f(d.get("eu")),
                                            _i(sh[0]), _f(sh[1] if len(sh) > 1 else None), _i(st[0]),
                                            _i(st[1] if len(st) > 1 else None), rp))
                elif k == "H":
                    rows["d_dmg"].append((rid, _i(p[1]), held(p[2], _i(p[1])), held(p[3], _i(p[1])), p[4], _f(p[5]),
                                          _i(p[6]), _f(p[7])))
                elif k == "W":
                    rows["d_shot"].append((rid, _i(p[1]), L(p[2]), p[3]))
                elif k == "R":
                    rows["d_res"].append((rid, _i(p[1]), _i(p[2]), *[_f(x) for x in p[3:15]],
                                          _f(p[15]) if len(p) > 15 else None))
                elif k == "V":
                    rows["d_vision"].append((rid, _i(p[1]), _i(p[2]), _i(p[3]), _i(p[4]), _i(p[5]), p[6]))
                elif k == "TR":
                    rows["d_teamrules"].append((rid, _i(p[1]), _i(p[2]), p[3] if len(p) > 3 else ""))
                elif k == "T":
                    d = _kv(p[2])
                    rows["d_teamstats"].append((rid, _i(p[1]), _i(d.get("frame")), json.dumps({a: _f(b) for a, b in d.items()})))
                elif k == "X":
                    feats[_i(p[2])] = [rid, _i(p[2]), p[3], _f(p[4]), _f(p[5]), _i(p[6]), _i(p[7]), _i(p[1]), None]
                elif k == "Y":
                    fr = feats.pop(_i(p[2]), None)
                    if fr:
                        fr[8] = _i(p[1])
                        rows["d_feat"].append(tuple(fr))
                elif k == "M":
                    rows["d_chat"].append((rid, _i(p[1]), _i(p[2]), p[3]))
                elif k == "K":
                    rows["d_ping"].append((rid, _i(p[1]), _i(p[2]), p[3], _i(p[4]), _i(p[5]), p[6] if len(p) > 6 else ""))
                elif k == "SPOT":
                    rows["d_spot"].append((rid, _i(p[1]), _i(p[2]), _f(p[3])))
                elif k == "START":
                    rows["d_start"].append((rid, _i(p[1]), _i(p[2]), _i(p[3])))
                elif k == "MAP":
                    rows["d_map"].append((rid, p[1], _i(p[2]), _i(p[3]), p[4], _f(p[5]), _f(p[6]), _f(p[7]), _f(p[8])))
                elif k in ("GR", "G"):  # G: the first captures, before the kind was renamed off the unit-given G
                    rows["d_terrain"].append((rid, _i(p[1]), _i(p[2]), _i(p[3]), _i(p[4]), p[5], p[6], p[7]))
                elif k == "TT":
                    rows["d_ttype"].append((rid, _i(p[1]), p[2], *[_f(x) for x in p[3:8]]))
                elif k == "MDEF":
                    mdefs.append((p[1], p[2], _f(p[3]), _f(p[4]), _f(p[5])))
                elif k == "WDEF":
                    wdefs.append((p[1], p[2], *[_f(x) for x in p[3:9]], p[9], _f(p[10]), _f(p[11])))
                elif k == "UDEF":
                    defs.append((p[1], *[_f(x) for x in p[2:11]], _i(p[11]), _f(p[12]), *[_i(x) for x in p[13:18]]))
            except (IndexError, KeyError) as e:
                errs[k] = errs.get(k, 0) + 1
                if errs[k] == 1:
                    print(f"line {n} ({k}): {e}: {line[:120]!r}", file=sys.stderr)
            if len(rows["d_pos"]) >= 50000:
                db.executemany("INSERT INTO d_pos VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)", rows["d_pos"])
                rows["d_pos"] = []
    if only_damage:
        db.executemany("INSERT INTO d_dmg VALUES (?,?,?,?,?,?,?,?)", rows["d_dmg"])
        db.commit()
        return n
    for fr in feats.values():
        rows["d_feat"].append(tuple(fr))
    for u, r in units.items():
        rows["d_unit"].append((rid, u, r["uid"], r["def_"], r["team"], r["builder"], r["x"], r["z"], r["born"], r["bb"],
                               r["done"], r["died"], r["ku"], r["kdef"], r["kteam"], r["weapon"], r["dx"], r["dz"]))
    for t, rs in rows.items():
        if rs:
            db.executemany(f"INSERT INTO {t} VALUES ({','.join('?' * len(rs[0]))})", rs)
    if mdefs:
        db.executemany("INSERT OR REPLACE INTO movedefs VALUES (?,?,?,?,?)", mdefs)
    if wdefs:
        db.executemany("INSERT OR REPLACE INTO weapondefs VALUES (?,?,?,?,?,?,?,?,?,?,?)", wdefs)
    if defs:
        db.executemany("INSERT OR REPLACE INTO unitdefs VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", defs)
    if errs:
        print("parse errors per kind:", errs, file=sys.stderr)
    db.execute("INSERT OR REPLACE INTO d_meta VALUES (?,?,?,?)", (rid, "done" if n > 0 else "empty", n, time.time()))
    db.commit()
    return n


def keep(rid, path):
    """Gzip the raw file into runs/replay_deep/<id>.tsv.gz (the source of every later re-ingest)."""
    os.makedirs(KEEP, exist_ok=True)
    dst = os.path.join(KEEP, rid + ".tsv.gz")
    with open(path, "rb") as src, gzip.open(dst, "wb") as out:
        while True:
            b = src.read(1 << 20)
            if not b:
                break
            out.write(b)
    return dst


def capture(db, rid, a, work):
    """play the demo with the analyzer and keep its capture"""
    import shutil
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import run_replay
    out = run_replay.play(argparse.Namespace(out=work, minutes=a.minutes), a.path)
    tsv = os.path.join(out, "LuaUI", "Config", "replay_deep.tsv")
    if not os.path.exists(tsv):
        sys.exit(f"no capture in {out}")
    print(f"{rid}: {ingest(db, rid, keep(rid, tsv))} lines")
    shutil.rmtree(out, ignore_errors=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["ingest", "reingest", "redamage", "capture", "status"])
    ap.add_argument("path", nargs="?")
    ap.add_argument("--id")
    ap.add_argument("--db", default=DB)
    ap.add_argument("--minutes", type=float, default=40.0, help="wall-clock limit for a capture (tool timeout)")
    a = ap.parse_args()
    db = connect(a.db)
    if a.cmd == "ingest":
        n = ingest(db, a.id, a.path)
        if not a.path.endswith(".gz"):
            keep(a.id, a.path)
        print(f"{a.id}: {n} lines")
    elif a.cmd == "capture":
        # one of our own games (runs/<run>/gNN/demos/*.sdfz) or any demo: play it with the analyzer and keep the capture,
        # so it can be laid out next to a winner's (replay_view.py build ours-<run> / <winner id>)
        rid = a.id or "ours-" + os.path.basename(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(a.path)))))
        work = os.path.join(ROOT, "runs", "replay_work")
        # one capture of a demo at a time: two at once (swing.py's overview and a spectator, rs237) share one work dir, and
        # the first to finish removed it under the other, which then reported "no capture" for a game already captured
        os.makedirs(work, exist_ok=True)
        lock = os.path.join(work, rid + ".lock")
        while True:
            try:
                os.close(os.open(lock, os.O_CREAT | os.O_EXCL))
                break
            except FileExistsError:
                if time.time() - os.path.getmtime(lock) > a.minutes * 60:
                    os.remove(lock)  # left by a capture that died
                else:
                    time.sleep(5)
        try:
            row = db.execute("SELECT status, lines FROM d_meta WHERE replay_id=?", (rid,)).fetchone()
            if row and row[0] == "done":
                print(f"{rid}: already captured ({row[1]} lines)")
                return
            capture(db, rid, a, work)
        finally:
            os.remove(lock)
    elif a.cmd == "redamage":
        # d_dmg alone, of every kept capture that is in the db: minutes, where a whole reingest writes 15 GB
        for (rid,) in db.execute("SELECT replay_id FROM d_meta WHERE status='done'").fetchall():
            raw = os.path.join(KEEP, rid + ".tsv.gz")
            if os.path.exists(raw):
                ingest(db, rid, raw, only_damage=True)
    elif a.cmd == "reingest":
        for fn in sorted(os.listdir(KEEP)):
            if fn.endswith(".tsv.gz"):
                rid = fn[:-7]
                print(rid, ingest(db, rid, os.path.join(KEEP, fn)), flush=True)
    else:
        for st, n, lines in db.execute("SELECT status, COUNT(*), SUM(lines) FROM d_meta GROUP BY status"):
            print(f"{st}: {n} replays, {lines} lines")
        for t in PER_REPLAY:
            print(f"  {t:12s} {db.execute(f'SELECT COUNT(*) FROM {t}').fetchone()[0]}")


if __name__ == "__main__":
    main()

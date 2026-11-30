#!/usr/bin/env python3
"""
Query library over the deep replay data (runs/replays_deep.db, filled by tools/replay_deep.py) joined with the replay
index and the per-minute tables (runs/replays.db). Every function answers a question a player's game raises, from the
game's own record: who built what, when, from where and with what; what each side had, saw and ordered; where fights
were and who won them; what the ground was like where it happened.

    from replaylib import Replay, find
    r = Replay("c5b7046b1aa3364cd62d3839a79cf25b")
    r.build_order(team=0, until_s=300)       # building by building, with builder, distance from start, cost
    r.economy(team=0, step_s=10)             # income, use, storage, waste each step
    r.unit(u)                                # one unit's life: orders, queue, states, path, damage
    r.fights()                               # damage clustered in time and place, metal lost per side
    r.apm()                                  # player orders per minute (lua and synced sources apart)
    r.seen(ally, f)                          # the enemy units an ally team saw at frame f (sight or radar)
    r.ground(x, z, f)                        # height, slope, terrain type and its speed factors
    r.speed_vs_ground(def_name)              # the speed a unit type really moved at against the slope it was on
    find(format="1v1", map_like="Comet%", winner_side="Armada")   # replay ids from the index

Unit ids are lives (`u`): the order of creation in that replay (the engine reuses ids of dead units).
"""
import json
import math
import os
import sqlite3
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
DEEP = os.path.join(ROOT, "runs", "replays_deep.db")
MAIN = os.path.join(ROOT, "runs", "replays.db")
INDEX = os.path.join(ROOT, "ref", "lib", "index.json")
FPS = 30  # engine frames per second


def _index():
    try:
        return {m["id"]: m for m in json.load(open(INDEX, encoding="utf-8"))}
    except OSError:
        return {}


def find(format=None, map_like=None, min_skill=None, winner_side=None, deep_only=True):
    """Replay ids matching the index fields (and with deep data, by default)."""
    db = sqlite3.connect(DEEP)
    have = {r[0] for r in db.execute("SELECT replay_id FROM d_meta WHERE status='done'")}
    out = []
    for rid, m in _index().items():
        if deep_only and rid not in have:
            continue
        if format and m.get("format") != format:
            continue
        if map_like and not _like(m.get("map") or "", map_like):
            continue
        if min_skill is not None and min((p[1] or 0) for p in m.get("players") or [[0, 0]]) < min_skill:
            continue
        if winner_side:
            sides = {p[2] for p in m.get("players") or [] if p[0] in (m.get("winners") or [])}
            if winner_side not in sides:
                continue
        out.append(rid)
    return out


def _like(s, pat):
    import fnmatch
    return fnmatch.fnmatch(s.lower(), pat.lower().replace("%", "*"))


def mmss(f):
    s = int(f // FPS)
    return f"{s // 60}:{s % 60:02d}"


class Replay:
    def __init__(self, rid, deep=DEEP, main=MAIN):
        self.id = rid
        self.db = sqlite3.connect(deep)
        self.db.row_factory = sqlite3.Row
        self.meta = _index().get(rid, {})
        self.teams = {}
        try:
            m = sqlite3.connect(main)
            for team, ally, side, name, skill, won in m.execute(
                    "SELECT team, ally, side, name, skill, won FROM teams WHERE replay_id=?", (rid,)):
                self.teams[team] = dict(ally=ally, side=side, name=name, skill=skill, won=won)
        except sqlite3.Error:
            pass
        if not self.teams and rid.startswith("ours-"):
            # our own games are in no replay index: their teams come from the run's start script (an empty map read
            # ally = team, right only in a 1v1 by luck)
            import glob
            import re
            for path in sorted(glob.glob(os.path.join(ROOT, "runs", rid[5:], "g*", "script.txt")))[:1]:
                txt = open(path, encoding="utf-8", errors="replace").read()
                ai = {int(m.group(1)): m.group(2) for m in re.finditer(r"\[ai(\d+)\]\s*\{.*?shortname=([^;]+);", txt, re.S)}
                for m in re.finditer(r"\[team(\d+)\]\s*\{([^}]*)\}", txt):
                    t, body = int(m.group(1)), m.group(2)
                    ally = re.search(r"allyteam=(\d+);", body)
                    side = re.search(r"side=([^;]+);", body)
                    self.teams[t] = dict(ally=int(ally.group(1)) if ally else t, side=side.group(1) if side else None,
                                         name=ai.get(t), skill=None, won=None)
        self.defs ={r["name"]: dict(r) for r in self.db.execute("SELECT * FROM unitdefs")}
        self.units = {r["u"]: dict(r) for r in self.db.execute("SELECT * FROM d_unit WHERE replay_id=? ORDER BY u", (rid,))}
        self.start = {r["team"]: (r["x"], r["z"]) for r in self.db.execute("SELECT * FROM d_start WHERE replay_id=?", (rid,))
                      if r["x"] or r["z"]}  # (0,0): playback had no start box result yet (Otago c5b7: both teams)
        for t, u in self.units.items():  # a start position the engine didn't give: where the commander appeared
            if u["team"] not in self.start and u["born_f"] <= FPS:
                self.start[u["team"]] = (u["x"], u["z"])
        self._terrain = None

    # --- small helpers -------------------------------------------------------------------------------------------
    def q(self, sql, *args):
        return [dict(r) for r in self.db.execute(sql, args)]

    def kind(self, u):
        """commander / constructor / factory / static / army / other, from the unit facts."""
        r = self.units.get(u)
        d = self.defs.get(r["def"]) if r else None
        if not d:
            return "?"
        if r["def"].endswith("com") or "com_" in r["def"]:
            return "commander"
        if d["factory"]:
            return "factory"
        if d["builder"] and not d["static"]:
            return "constructor"
        if d["static"]:
            return "static"
        return "army" if d["armed"] else "other"

    def label(self, u):
        r = self.units.get(u)
        return f"{r['def']}#{u}" if r else f"?#{u}"

    def dist_start(self, u):
        r = self.units[u]
        s = self.start.get(r["team"])
        return math.hypot(r["x"] - s[0], r["z"] - s[1]) if s else None

    def player(self, team):
        t = self.teams.get(team, {})
        return f"{t.get('name', 'team' + str(team))} ({t.get('side', '?')}{', won' if t.get('won') else ''})"

    # --- building by building ------------------------------------------------------------------------------------
    def build_order(self, team, until_s=None):
        """Every unit the team made: start and finish time, builder (unit and kind), distance from start, metal."""
        out = []
        for u, r in self.units.items():
            if r["team"] != team or r["born_f"] == 0:
                continue
            if until_s is not None and r["born_f"] > until_s * FPS:
                break
            d = self.defs.get(r["def"], {})
            b = r["builder_u"]
            out.append(dict(u=u, start=r["born_f"], done=r["done_f"], died=r["died_f"], unit=r["def"],
                            builder=self.label(b) if b is not None else "-", by=self.kind(b) if b is not None else "-",
                            dist=round(self.dist_start(u) or 0), metal=d.get("cost_m"), x=r["x"], z=r["z"]))
        return out

    # --- economy -------------------------------------------------------------------------------------------------
    def economy(self, team, step_s=10):
        rows = self.q("SELECT * FROM d_res WHERE replay_id=? AND team=? ORDER BY f", self.id, team)
        out = []
        for r in rows:
            if (r["f"] // FPS) % step_s:
                continue
            m_waste = r["m_inc"] - r["m_exp"] if r["m_cur"] >= r["m_sto"] * 0.999 else 0.0  # storage full: what can't be kept
            e_waste = r["e_inc"] - r["e_exp"] if r["e_cur"] >= r["e_sto"] * 0.999 else 0.0
            out.append(dict(f=r["f"], m_inc=r["m_inc"], m_exp=r["m_exp"], m_pull=r["m_pull"], m_cur=r["m_cur"],
                            m_sto=r["m_sto"], m_waste=max(0, m_waste), e_inc=r["e_inc"], e_exp=r["e_exp"],
                            e_pull=r["e_pull"], e_cur=r["e_cur"], e_sto=r["e_sto"], e_waste=max(0, e_waste),
                            m_stall=r["m_cur"] < 1 and r["m_pull"] > r["m_inc"],
                            e_stall=r["e_cur"] < 1 and r["e_pull"] > r["e_inc"], wind=r["wind"]))
        return out

    def owned(self, team, f):
        """Units alive and finished at frame f, by kind, with their metal."""
        by = defaultdict(lambda: [0, 0.0])
        for u, r in self.units.items():
            if r["team"] != team or r["born_f"] > f or (r["died_f"] is not None and r["died_f"] <= f):
                continue
            if r["done_f"] is None or r["done_f"] > f:
                if r["born_f"] != 0:
                    continue
            k = self.kind(u)
            by[k][0] += 1
            by[k][1] += self.defs.get(r["def"], {}).get("cost_m") or 0
        return {k: dict(n=v[0], metal=round(v[1])) for k, v in by.items()}

    # --- one unit ------------------------------------------------------------------------------------------------
    def unit(self, u):
        r = dict(self.units[u])
        r["kind"] = self.kind(u)
        r["cmds"] = self.q("SELECT f, cmd, params, opts, source FROM d_cmd WHERE replay_id=? AND u=? ORDER BY f", self.id, u)
        r["queue"] = self.q("SELECT f, queue FROM d_queue WHERE replay_id=? AND u=? ORDER BY f", self.id, u)
        r["states"] = self.q("SELECT * FROM d_state WHERE replay_id=? AND u=? ORDER BY f", self.id, u)
        r["path"] = self.q("SELECT f, x, z, y, hp, hp_abs, vx, vz, heading, los FROM d_pos WHERE replay_id=? AND u=? ORDER BY f",
                           self.id, u)
        r["dealt"] = self.q("SELECT vic_u, weapon, SUM(dmg) dmg, SUM(hits) hits FROM d_dmg WHERE replay_id=? AND att_u=? "
                            "GROUP BY vic_u, weapon ORDER BY dmg DESC", self.id, u)
        r["taken"] = self.q("SELECT att_u, weapon, SUM(dmg) dmg, SUM(hits) hits FROM d_dmg WHERE replay_id=? AND vic_u=? "
                            "GROUP BY att_u, weapon ORDER BY dmg DESC", self.id, u)
        r["shots"] = self.q("SELECT weapon, COUNT(*) n FROM d_shot WHERE replay_id=? AND u=? GROUP BY weapon", self.id, u)
        r["built"] = [x for x in self.units.values() if x["builder_u"] == u]
        return r

    def queue_at(self, u, f):
        rows = self.q("SELECT f, queue FROM d_queue WHERE replay_id=? AND u=? AND f<=? ORDER BY f DESC LIMIT 1", self.id, u, f)
        return rows[0]["queue"].split(";") if rows and rows[0]["queue"] else []

    def off_periods(self, def_like="%solar%"):
        """Each unit of these types: the spans it was closed (armored) or turned off (inactive), and energy lost."""
        out = []
        for st_u in {r["u"] for r in self.db.execute(
                "SELECT DISTINCT s.u FROM d_state s JOIN d_unit d ON d.replay_id=s.replay_id AND d.u=s.u "
                "WHERE s.replay_id=? AND d.def LIKE ?", (self.id, def_like))}:
            rows = self.q("SELECT f, active, armored, em FROM d_state WHERE replay_id=? AND u=? ORDER BY f", self.id, st_u)
            span = None
            peak = max((r["em"] or 0) for r in rows) if rows else 0
            for r in rows:
                off = (r["armored"] == 1) or (r["active"] == 0 and (self.units[st_u]["done_f"] or 1e9) <= r["f"])
                if off and span is None:
                    span = r["f"]
                elif not off and span is not None:
                    out.append(dict(u=st_u, unit=self.units[st_u]["def"], off=span, on=r["f"],
                                    lost_e=round(peak * (r["f"] - span) / FPS)))
                    span = None
            if span is not None:
                end = self.units[st_u]["died_f"] or rows[-1]["f"]
                out.append(dict(u=st_u, unit=self.units[st_u]["def"], off=span, on=None, lost_e=round(peak * (end - span) / FPS)))
        return sorted(out, key=lambda x: x["off"])

    # --- fights --------------------------------------------------------------------------------------------------
    def fights(self, gap_s=None, radius=None):
        """Damage clustered into fights: seconds closer than gap_s and places closer than radius belong together.
        Defaults are the game's own scale: the longest weapon range seen in this replay's damage for the radius,
        and the slowest reload among those weapons for the gap (a fight pauses no longer than its slowest gun)."""
        rows = self.q("SELECT sec, att_u, vic_u, weapon, dmg FROM d_dmg WHERE replay_id=? AND att_u IS NOT NULL ORDER BY sec",
                      self.id)
        wd = {r["weapon"]: r for r in self.q("SELECT weapon, range, reload FROM weapondefs")}
        used = [wd[r["weapon"]] for r in rows if r["weapon"] in wd]
        radius = radius or max((w["range"] for w in used), default=500)
        gap_s = gap_s or max(1, math.ceil(max((w["reload"] for w in used), default=1)))
        pos = {}
        for p in self.db.execute("SELECT f, u, x, z FROM d_pos WHERE replay_id=? AND u IN (SELECT DISTINCT vic_u FROM d_dmg "
                                 "WHERE replay_id=?)", (self.id, self.id)):
            pos[(p[1], p[0] // FPS)] = (p[2], p[3])
        clusters = []
        for r in rows:
            v = r["vic_u"]
            xy = pos.get((v, r["sec"])) or (self.units[v]["dx"], self.units[v]["dz"]) if v in self.units else None
            if not xy or xy[0] is None:
                continue
            best = None
            for c in clusters[-20:]:
                if r["sec"] - c["last"] <= gap_s and math.hypot(xy[0] - c["x"], xy[1] - c["z"]) <= radius:
                    best = c
            if best is None:
                best = dict(first=r["sec"], last=r["sec"], x=xy[0], z=xy[1], n=0, dmg=defaultdict(float), units=set())
                clusters.append(best)
            best["last"] = r["sec"]
            best["n"] += 1
            best["x"] += (xy[0] - best["x"]) / best["n"]
            best["z"] += (xy[1] - best["z"]) / best["n"]
            at = self.units.get(r["att_u"], {}).get("team")
            best["dmg"][at] += r["dmg"]
            best["units"].update((r["att_u"], v))
        out = []
        for c in clusters:
            lost = defaultdict(float)
            for u in c["units"]:
                d = self.units.get(u)
                if d and d["died_f"] is not None and c["first"] * FPS <= d["died_f"] <= (c["last"] + gap_s) * FPS:
                    lost[d["team"]] += self.defs.get(d["def"], {}).get("cost_m") or 0
            out.append(dict(start=c["first"], end=c["last"], x=round(c["x"]), z=round(c["z"]),
                            dmg={k: round(v) for k, v in c["dmg"].items()}, lost={k: round(v) for k, v in lost.items()},
                            units=len(c["units"])))
        return out

    # --- orders --------------------------------------------------------------------------------------------------
    def apm(self, step_s=60):
        """Orders per minute per team, from the player (source 'player') apart from widgets (lua) and the engine."""
        out = defaultdict(lambda: defaultdict(lambda: defaultdict(int)))
        for r in self.db.execute("SELECT f, team, source FROM d_cmd WHERE replay_id=?", (self.id,)):
            out[r[1]][r[0] // (FPS * step_s)][r[2]] += 1
        return {t: {m: dict(v) for m, v in sorted(d.items())} for t, d in out.items()}

    def shift_share(self, team):
        """Share of the team's player orders given with shift (queued behind the current order: opts bit 32)."""
        rows = self.q("SELECT opts FROM d_cmd WHERE replay_id=? AND team=? AND source='player'", self.id, team)
        return sum(1 for r in rows if (r["opts"] or 0) & 32) / max(1, len(rows))

    # --- sight ---------------------------------------------------------------------------------------------------
    def seen(self, ally, f):
        """Enemy units the ally team had in sight (1) or radar (2) at the sample nearest frame f."""
        f0 = self.db.execute("SELECT f FROM d_pos WHERE replay_id=? AND f<=? ORDER BY f DESC LIMIT 1", (self.id, f)).fetchone()
        if not f0:
            return []
        out = []
        for r in self.db.execute("SELECT u, x, z, los, hp FROM d_pos WHERE replay_id=? AND f=?", (self.id, f0[0])):
            u = self.units.get(r[0])
            if not u or self.teams.get(u["team"], {}).get("ally") == ally:
                continue
            bits = (r[3] >> (2 * ally)) & 3
            if bits:
                out.append(dict(u=r[0], unit=u["def"], x=r[1], z=r[2], hp=r[4], sight=bool(bits & 1), radar=bool(bits & 2)))
        return out

    def vision_share(self, ally):
        """Per vision sample: share of the map in sight and in radar for the ally team."""
        out = []
        for r in self.db.execute("SELECT f, grid FROM d_vision WHERE replay_id=? AND ally=? ORDER BY f", (self.id, ally)):
            g = r[1]
            n = max(1, len(g))
            out.append(dict(f=r[0], sight=sum(c in "23" for c in g) / n, radar=sum(c in "13" for c in g) / n))
        return out

    # --- ground --------------------------------------------------------------------------------------------------
    def _ground(self, f):
        if self._terrain is None:
            self._terrain = self.q("SELECT * FROM d_terrain WHERE replay_id=? ORDER BY f", self.id)
            for t in self._terrain:
                t["h"] = [int(v) for v in t["heights"].split(",")]
                t["s"] = [int(v) for v in t["slopes"].split(",")]
                t["t"] = t["types"].split(",")
            self._ttype = {str(r["type"]): r for r in self.q("SELECT * FROM d_ttype WHERE replay_id=?", self.id)}
        best = None
        for t in self._terrain:
            if t["f"] <= f:
                best = t
        return best or (self._terrain[0] if self._terrain else None)

    def ground(self, x, z, f=0):
        g = self._ground(f)
        if not g:
            return None
        c = min(g["cols"] - 1, max(0, int(x // g["cell"])))
        r = min(g["rows"] - 1, max(0, int(z // g["cell"])))
        i = r * g["cols"] + c
        tt = self._ttype.get(g["t"][i], {})
        return dict(height=g["h"][i], slope=g["s"][i] / 1000.0, type=tt.get("name", g["t"][i]),
                    tank=tt.get("tank"), kbot=tt.get("kbot"), hover=tt.get("hover"), ship=tt.get("ship"))

    def speed_vs_ground(self, def_name):
        """Each moving sample of the type: the speed it really had and the slope under it (bins of the map's own
        slope spread), against the speed in its unit facts."""
        top = self.defs.get(def_name, {}).get("speed") or 0
        pts = []
        for r in self.db.execute("SELECT p.f, p.x, p.z, p.vx, p.vz FROM d_pos p JOIN d_unit d ON d.replay_id=p.replay_id AND "
                                 "d.u=p.u WHERE p.replay_id=? AND d.def=?", (self.id, def_name)):
            v = math.hypot(r[3] or 0, r[4] or 0)
            if v <= 0:
                continue
            g = self.ground(r[1], r[2], r[0])
            if g:
                pts.append((g["slope"], v))
        if not pts:
            return dict(unit=def_name, top=top, bins=[])
        pts.sort()
        k = max(1, int(math.sqrt(len(pts))))  # bins: square root of the sample count
        bins = []
        for i in range(0, len(pts), max(1, len(pts) // k)):
            chunk = pts[i:i + max(1, len(pts) // k)]
            bins.append(dict(slope=round(sum(p[0] for p in chunk) / len(chunk), 3),
                             speed=round(sum(p[1] for p in chunk) / len(chunk), 1), n=len(chunk)))
        return dict(unit=def_name, top=top, bins=bins)

    # --- talk ----------------------------------------------------------------------------------------------------
    def chat(self):
        return self.q("SELECT f, player, text FROM d_chat WHERE replay_id=? ORDER BY f", self.id) + \
            [dict(f=r["f"], player=r["player"], text=f"[{r['kind']} {r['x']},{r['z']}] {r['text']}")
             for r in self.q("SELECT * FROM d_ping WHERE replay_id=? ORDER BY f", self.id)]

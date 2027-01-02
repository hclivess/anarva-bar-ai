"""The live page and its API: the game being played, or any finished one, at http://localhost:8790 (owner, 2026-11-30: "can
you do output while the games are running? some progress report here in the window OR run a web service"; 2026-12-23:
"overhaul the live replay local website"). The page is tools/live.html; page and API are drawn from the same data().

  python tools/live.py [port] [--runs DIR] [--cache DIR]     (default 8790, this repository's runs/)

Read-only: the game and its record are never touched. Sources, per run:
  runs/<run>/g00/infolog.txt                  the harness truth lines (both teams), our checks, the army's decisions
  runs/<run>/g00/LuaUI/Config/live_map.txt     the ground, written once by the harness widget
  runs/<run>/g00/LuaUI/Config/live_units.txt   every unit where it stands, rewritten every 5 game seconds
  runs/<run>/g00/LuaUI/Config/live_units_hist.txt  every unit snapshot of the game, for the replay (older games: their
                                               deep capture in runs/replays_deep.db, `tools/game_view.py capture`)
  runs/<run>/g00/LuaUI/Config/live_series.txt  each team's economy every 5 game seconds; from 2026-12-08 also its build
                                               power, converters, reclaim, repair, distance walked and the engine's
                                               produced/used/wasted (`-` where the game publishes none)
  runs/<run>/g00/LuaUI/Config/live_dmg_hist.txt  damage dealt by each unit type, every 5 s
  older games: build power from the unit history x runs/replays_deep.db unitdefs, converter capacity from each Anarva
  team's `[ANV-SIM] conv=`; the rest shows "not recorded" (data.json `statsrc` names each stat's source)
The files that grow are read from where the last reading stopped (Tail, Log), never from the start again. A finished
game's views are kept in runs/<run>/overview/ (or under --cache) for the next start.

Serves / (the page), /data.json, /history.json[?since=frame], /map.json, /walks.json?t=seconds, /overview.json, /log.json?tag= and /api
(/api/flags, /api/view/<key>[?at=m:ss], /api/walks?at=m:ss, /api/text/<tool>, /api/log/<TAG>), all with ?run=, by default the newest run.
"""
import argparse
import bisect
import collections
import glob
import gzip
import hashlib
import http.server
import json
import math
import os
import pickle
import re
import shutil
import socket
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse
# this folder on the import path: run with -I (the script's folder left off) `import decision_gate` in flags() worked only
# after an /api request had added it, and the first /api/flags of a fresh server came back without the gate's faults
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
# where the games are, and where worked-out views are kept (None: each run's own overview/ folder). `--runs` and
# `--cache` point a copy of this page elsewhere; they travel to the tools it starts (stances.py, issues.py) as these two
RUNS = os.environ.get("ANV_RUNS") or os.path.join(ROOT, "runs")
CACHE = os.environ.get("ANV_CACHE") or None
PORT = 8790
TEAM = (r"team=(\d+) units=\d+ army_m=(\d+) static_m=(\d+) m_inc=([\d.]+) e_inc=(\d+) m=(\d+)/(\d+) e=(\d+)/(\d+) "
        r"killed_m=(\d+) lost_m=(\d+)")
STAT = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ " + TEAM + r"([^\n]*)")
SER = re.compile(r"(\d+) " + TEAM + r"([^\n]*)")
# the further stats at the end of a team line (the harness's `moreLine`, games from 2026-12-08 on): each a number, or `-`
# where the game publishes none; a line without them (older games, the memory runs' play.rs) has none of them
MORE = ("bp", "bp_used", "bp_s", "bp_used_s", "conv_cap", "conv_use", "conv_e", "conv_m", "rec_m", "rec_e", "rev", "rev_m",
        "walk", "m_prod", "m_used", "m_excess", "e_prod", "e_used", "e_excess", "killed_n", "lost_n", "rep_hp", "rep_m",
        "juno_n", "nuke_out", "nuke_in") + tuple("dd_" + k for k in (
    "laser", "plasma", "missile", "torpedo", "bomb", "lightning", "flame", "dgun", "emg", "nuke", "explosion", "other")) + tuple("dt_" + k for k in (
    "building", "commander", "bot", "vehicle", "hover", "air", "ship", "sub", "t1", "t2", "t3", "light", "heavy"))
STEP = 30 * 10  # a chart point per 10 game seconds


class Kept(dict):
    """A cache that holds its `n` newest entries and forgets the oldest: nothing here may grow with the games looked at
    (CLAUDE.md, "anything that grows without limit is unacceptable"; before 2026-12-23 every run opened stayed in ten
    dicts until the server was stopped)."""

    def __init__(self, n):
        super().__init__()
        self.n, self.lock = n, threading.Lock()

    def __setitem__(self, k, v):
        with self.lock:
            super().pop(k, None)
            super().__setitem__(k, v)
            while len(self) > self.n:
                super().pop(next(iter(self)))


class Tail:
    """The complete lines a file gained since it was last asked. A game's log is only ever added to, so a live game costs
    what it wrote since the last look and never its whole log again (v1a83: 20 MB of log and a 48 MB tape at 37:03).
    A file that became shorter or begins otherwise is another file: it is read from the start, and `new` says so."""

    def __init__(self, path):
        self.path, self.pos, self.head = path, 0, b""

    def read(self, most=None):
        """(text, new): the lines added, at most about `most` bytes of them; `new` when they begin the file again."""
        try:
            with open(self.path, "rb") as fh:
                size = os.fstat(fh.fileno()).st_size
                head = fh.read(len(self.head) or min(size, 256))
                new = self.pos == 0 or size < self.pos or head != self.head
                if new:
                    self.pos, self.head = 0, head
                if size <= self.pos:
                    return "", new
                fh.seek(self.pos)
                raw = fh.read(most or size - self.pos)
        except OSError:
            return "", False
        cut = raw.rfind(b"\n") + 1  # a line still being written waits for its end
        self.pos += cut
        text = raw[:cut].decode("utf-8", "replace")
        return (text.replace("\r\n", "\n") if "\r" in text else text), new

    def parts(self, most=1 << 24):
        """The same in pieces, so a 48 MB tape is never held whole."""
        while True:
            text, new = self.read(most)
            if not text:
                return
            yield text, new


LINE_TAG = re.compile(r"\[(ANV-[A-Z0-9-]+|HARNESS[A-Z0-9-]*|ANV)\]")
LINE_F = re.compile(r"\bf=(\d+)")


class Log:
    """An infolog read by what was added to it. Every pattern a view asks for runs over the new lines only and its matches
    are kept, so the views of a live game are worked out from its record so far without reading the log again
    (v1a83: 3.6 s a refresh over the whole text before, each time a line was added). `all(pattern, tags)` gives every
    match of the game so far as a tuple of its groups; `tags` names the lines it can match on, and only those are
    searched. A pattern first asked for later reads the log once. Also the line count per tag and minute (overview())."""

    def __init__(self, path=None, text=None):
        self.tail = Tail(path) if path else None
        self.found, self.tags, self.fresh, self.new = {}, {}, None, False
        if text is not None:
            self._add(text)
            self.fresh = text
            self.index = self._split(text)

    @staticmethod
    def _split(text):
        """The lines by their first tag, each with its place, so a pattern over two tags still reads them in order."""
        by = {}
        for i, ln in enumerate(text.split("\n")):
            m = LINE_TAG.search(ln)
            if m:
                by.setdefault(m.group(1), []).append((i, ln))
        return by

    @staticmethod
    def _over(text, index, tags, own=None):
        end = "" if own is None else f"@t{own}"
        if not tags:
            return text if own is None else "\n".join(ln for ln in text.split("\n") if ln.endswith(end))
        rows = index.get(tags[0], ()) if len(tags) == 1 else sorted(x for t in tags for x in index.get(t, ()))
        return "\n".join(ln for _, ln in rows if ln.endswith(end))

    @staticmethod
    def _match(rx, text):
        return [m.groups() for m in rx.finditer(text)]

    def _count(self, index):
        for tag, lines in index.items():
            if tag == "ANV":
                continue
            e = self.tags.setdefault(tag, {"n": 0, "per_min": {}})
            e["n"] += len(lines)
            for _, ln in lines:
                f = LINE_F.search(ln)
                if f:
                    mi = int(f.group(1)) // 1800
                    e["per_min"][mi] = e["per_min"].get(mi, 0) + 1

    def _add(self, text):
        index = self._split(text)
        self._count(index)
        for (pat, tags, own), rows in self.found.items():
            rows += self._match(re.compile(pat), self._over(text, index, tags, own))
        return index

    def feed(self):
        """Read what was added. True when the log is another one than before: whatever was drawn from it is void."""
        text, new = self.tail.read()
        again = new and bool(self.found)
        if new:
            self.found, self.tags = {}, {}
        index = self._add(text) if text else {}
        if new:   # the first reading: its patterns come one by one, from the text still at hand (settle() lets go of it)
            self.fresh, self.index = text, index
        return again

    def settle(self):
        """The views are done: the text itself is not kept, only what was found in it."""
        if self.tail:
            self.fresh = self.index = None

    def all(self, pat, *tags, own=None):
        k = (pat, tags, own)
        if k not in self.found:
            text, index = self.fresh, self.index if self.fresh is not None else None
            if text is None:  # asked for the first time after the log was read: once from its start to where it was read
                with open(self.tail.path, "rb") as fh:
                    text = fh.read(self.tail.pos).decode("utf-8", "replace").replace("\r\n", "\n")
                index = self._split(text) if tags else {}
            self.found[k] = self._match(re.compile(pat), self._over(text, index, tags, own))
        return self.found[k]


class Own:
    """The log of one of our teams: only the lines it signed (`@tN` at their end). Our teams write into one log, line by
    line; what pairs a line with the next one (a raid's sending with its end, a stance with the one after it) paired the
    lines of different teams (v1a165, 2026-12-26)."""

    def __init__(self, log, team):
        self.log, self.team = log, team

    def all(self, pat, *tags):
        return self.log.all(pat, *tags, own=self.team)


def pace(L):
    """How fast the game ran, by game minute: [its end (s), game seconds a real second, the same had only our AIs' work taken
    time, real seconds the minute took, seconds of them our AIs worked (all of ours, one after another)]. From the clock each
    log line begins with, at the first `[ANV-TIME] ms per minute` of each minute (owner, 2026-12-28: "add a new chart on the
    live page: game speed (a multiple of real time) to see the impact of churn")"""
    at, ours = {}, {}
    for h, m, s, f, ms in getattr(L, "log", L).all(
            r"\[t=(\d+):(\d+):([\d.]+)\][^\n]*?\[ANV-TIME\] f=(\d+) ms per minute: [^\n]*?total=(\d+)", "ANV-TIME"):
        # (four AIs log it some frames apart, one on its own round: v1a212 5:00 came in five pieces, one of 0.0 s)
        f = (int(f) + 900) // 1800 * 1800
        at.setdefault(f, int(h) * 3600 + int(m) * 60 + float(s))
        ours[f] = ours.get(f, 0) + int(ms) / 1000
    out, fs = [], sorted(at)
    for a, b in zip(fs, fs[1:]):
        game, real = (b - a) / 30, at[b] - at[a]
        if real > 0:
            out.append([b / 30, round(game / real, 2), round(game / ours[b], 2) if ours[b] else None, round(real, 1), round(ours[b], 1)])
    return out


def as_log(x):
    """A view's log: the game's own, or one made from a text given whole (the tools and tests that hold one)."""
    return x if isinstance(x, (Log, Own)) else Log(text=x or "")


def log_path(g00):
    """The log a game's pages are read from: that of all our players. While it runs they write into one, `infolog.txt`; at its end `swing.py` splits it, and
    `infolog.txt` is player 0's alone, unsigned, the whole kept as `infolog_all.txt`. Read by the old name, every finished 4v4 lost its roles and its decisions
    on the map (v1a272 to v1a275; owner, 2027-01-02: "i do not see any roles on v1a275")"""
    whole = os.path.join(g00, "infolog_all.txt")
    return whole if os.path.isfile(whole) else os.path.join(g00, "infolog.txt")


class Game:
    """What is kept of one run between two looks: how far each of its files was read and what was found there."""

    def __init__(self, run):
        self.run, self.lock = run, threading.RLock()
        g00 = os.path.join(RUNS, *run.split("/"), "g00")
        self.cfg = os.path.join(g00, "LuaUI", "Config")
        self.g00, self.at = g00, log_path(g00)
        self.log = Log(self.at)
        self.files = {}     # path -> (Tail, state): the parsers of the other files, each its own state
        self.snap = {}      # what -> {frame: value}: per_snap()
        self.hist = threading.RLock()   # history() is asked by the page's own request too, not only by a working-out

    def tail(self, path, state):
        """The reader of a file and what its parser made of it so far, begun by `state()` and again when the file is new."""
        if path not in self.files:
            self.files[path] = [Tail(path), state()]
        return self.files[path]


GAMES = Kept(6)   # the runs lately looked at: a history is some 30 MB held, and a reader follows a game or two


def game(run):
    # (a game whose log was split since is read anew: `log_path`)
    split = lambda g: g is None or g.at != log_path(g.g00)  # noqa: E731
    g = GAMES.get(run)
    if split(g):
        with _LOCK:
            g = GAMES.get(run)
            if split(g):
                g = GAMES[run] = Game(run)
    return g


def per_snap(run, what, H, fn, want=None):
    """`fn(i)` for every unit snapshot of the history (`want`: only those at these frames), worked out once each: a
    snapshot never changes, so a live game's next look pays for the new ones only (v1a77 at 40:00: 5104 coverage unions
    again on every change of the log, 45 s of the page's 142 s). The last one is not kept: the game may still be writing
    it."""
    was = game(run).snap.setdefault(what, {})
    out, last = {}, len(H["frames"]) - 1
    for i, f in enumerate(H["frames"]):
        if want is not None and f not in want:
            continue
        v = was.get(f)
        if v is None:
            v = fn(i)
            if i < last:
                was[f] = v
        out[f] = v
    return out


class Index:
    """Every run folder with its log's time and its commit, from one listing of the folder. The list, the outcomes and the
    versions asked `runs/*` file by file, six times a request (3,300 folders, 0.6 s each); a finished game's log is not
    looked at again: only a folder that is new or changed, or whose log was written in the last two hours."""

    FRESH = 7200

    def __init__(self, sub=""):
        self.sub, self.seen, self.lock = sub, {}, threading.Lock()

    def scan(self):
        top, now, seen = os.path.join(RUNS, self.sub) if self.sub else RUNS, time.time(), {}
        with self.lock:
            try:
                entries = list(os.scandir(top))
            except OSError:
                entries = []
            for e in entries:
                if not e.is_dir() or (not self.sub and e.name == "sim"):
                    continue
                dm, was = e.stat().st_mtime_ns, self.seen.get(e.name)
                if was is None or was["dm"] != dm or now - (was["log"] or dm / 1e9) < self.FRESH:
                    try:
                        log = os.path.getmtime(os.path.join(e.path, "g00", "infolog.txt"))
                    except OSError:
                        log = None
                    was = {"dm": dm, "log": log, "commit": None if self.sub else _commit(e.path)}
                seen[e.name] = was
            self.seen = seen
            return seen

    def newest(self):
        """The names of the runs with a log, the newest first."""
        seen = self.scan()
        return sorted((n for n, v in seen.items() if v["log"]), key=lambda n: -seen[n]["log"])


REAL, SIMS = Index(), Index("sim")


def deepdb():
    """The deep capture's database, read only, or None: the unit defs, the weapon defs and the captured games."""
    p = os.path.join(RUNS, "replays_deep.db")
    return sqlite3.connect(f"file:{p}?mode=ro", uri=True) if os.path.exists(p) else None


def replaydb():
    p = os.path.join(RUNS, "replays.db")
    return sqlite3.connect(f"file:{p}?mode=ro", uri=True) if os.path.exists(p) else None


def runs():
    """The newest 25 real games, by their log's time."""
    return REAL.newest()[:25]


_OUTCOME = Kept(400)


def outcome(run):
    """A run's result for the run list: "win", "loss", "draw", or None while it plays or has none (owner, 2026-12-10: "in
    the match selection drop down menu add a little dot - green for win, red for loss"). From the harness's RESULT line
    in the infolog's tail, team 0's ally team as ours (as `data()`); kept per infolog size, so a finished game is read
    once. On the page: the dot before each run in the game list; in the API: `outcomes` in every `/api` answer."""
    log = os.path.join(RUNS, *run.split("/"), "g00", "infolog.txt")
    try:
        size = os.path.getsize(log)
    except OSError:
        return None
    hit = _OUTCOME.get(run)
    if hit and hit[0] == size:
        return hit[1]
    res = None
    try:
        with open(log, "rb") as fh:
            fh.seek(max(0, size - 262144))
            tail = fh.read().decode("utf-8", "replace")
        m = re.search(r"\[HARNESS\] RESULT winners=([\d,]*)", tail)
        if m:
            won = [x for x in m.group(1).split(",") if x]
            mine = str(setup(run).get(0, {}).get("ally", 0))
            res = "win" if mine in won else ("draw" if not won else "loss")
    except OSError:
        pass
    _OUTCOME[run] = (size, res)
    return res


_MAPN = Kept(400)


def mapname(run):
    """The map a run played, from the engine's own line near the top of its log ('using map "Hooked 1.1.1"'). Read once
    per run: a game doesn't change its map, and the run list asks for 65 of them on every answer."""
    if run in _MAPN:
        return _MAPN[run]
    name = ""
    try:
        with open(os.path.join(RUNS, *(run or "-").split("/"), "g00", "infolog.txt"), encoding="utf-8", errors="replace") as fh:
            m = re.search(r'using map "([^"]+)"', fh.read(200000))
        name = m.group(1) if m else ""
    except OSError:
        pass
    # a game played in memory has no engine to log it: its start script, copied from its tape's game, names the map
    # (owner, 2026-12-09: "in memory replay doesnt show any units at all": no map, so nothing was drawn)
    if not name:
        try:
            with open(os.path.join(RUNS, *(run or "-").split("/"), "g00", "script.txt"), encoding="utf-8", errors="replace") as fh:
                m = re.search(r"(?im)^\s*mapname\s*=\s*([^;\r\n]+);", fh.read())
            name = m.group(1).strip() if m else ""
        except OSError:
            pass
    if name:   # none yet: the game is still loading, asked again
        _MAPN[run] = name
    return name


_ICONS = {}   # "table": {unit code: [icon file, size in the game]}, "files": {icon file: its place in the game's pool}


def icons():
    """The game's own unit icons, read from the installed game's newest package that has them; empty where the game is not
    installed (the page then draws dots). Owner, 2026-12-24, of the marks the page drew: "i have no idea what is what"."""
    if _ICONS:
        return _ICONS
    table, held = {}, {}
    for sdp in sorted(glob.glob(game_files.DATA + "/packages/*.sdp"), key=os.path.getmtime, reverse=True):
        try:
            held = {name.lower(): md5 for name, md5, _ in game_files.files(sdp)}
            text = game_files.held(held["gamedata/icontypes.lua"]).decode("utf-8", "replace")
        except (KeyError, OSError, EOFError, IndexError):   # another game's package, or one still being fetched
            continue
        for code, path, size in re.findall(r'(\w+)\s*=\s*\{\s*bitmap\s*=\s*"icons/([^"]+)",\s*size\s*=\s*([\d.]+)', text):
            if "icons/" + path.lower() in held:
                table[code] = [path, float(size)]
        if table:
            break
    _ICONS.update(table=table, files={f: held["icons/" + f.lower()] for f, _ in table.values()})
    return _ICONS


_MAPF = Kept(64)   # map name -> a file with its ground


def mapfile(run):
    """The ground of the run's map: its own record, else the newest record of another game on the same map (the ground
    is a fact of the map; games before rs107 never wrote one)."""
    own = os.path.join(RUNS, *(run or "-").split("/"), "g00", "LuaUI", "Config", "live_map.txt")
    if os.path.exists(own):
        return own
    name = mapname(run)
    if not name:
        return None
    if os.path.exists(_MAPF.get(name) or ""):
        return _MAPF[name]
    for n in REAL.newest():
        p = os.path.join(RUNS, n, "g00", "LuaUI", "Config", "live_map.txt")
        try:
            with open(p, encoding="utf-8", errors="replace") as fh:
                if fh.readline().split(" ", 3)[-1].strip() == name:
                    _MAPF[name] = p
                    return p
        except OSError:
            continue
    return None


def setup(run):
    """Who plays whom, from the game's start script (`_script.txt`, the harness's copy; else `script.txt`): each team's
    ally team, faction, the AI that plays it (its short name; a team with no AI is a player's) and that AI's level
    (`profile`, None where the script names none). The page is not
    always Anarva against BARb (owner, 2026-12-03, rs278: an 8v8 of Anarva against Anarva): the sides come from here."""
    teams = {}
    for fn in ("_script.txt", "script.txt"):
        path = os.path.join(RUNS, *(run or "-").split("/"), "g00", fn)
        if not os.path.exists(path):
            continue
        with open(path, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        stack, secs, head = [], {}, None
        for ln in text.splitlines():
            ln = ln.strip()
            m = re.fullmatch(r"\[(\w+)\]", ln)
            if m:
                head = m.group(1).lower()
            elif ln == "{":
                stack.append(head)
                if len(stack) == 2:
                    secs.setdefault(head, {})
            elif ln == "}":
                if stack:
                    stack.pop()
            elif "=" in ln and (len(stack) == 2 or len(stack) == 3 and stack[2] == "options"):
                k, v = ln.rstrip(";").split("=", 1)
                # an AI's options stand on one line, `profile=hard_aggressive;game_config=1;`
                secs[stack[1]][k.strip().lower()] = v.split(";")[0].strip()
        for name, kv_ in secs.items():
            m = re.fullmatch(r"team(\d+)", name)
            if m:
                t = teams.setdefault(int(m.group(1)), {"ai": None})
                t["ally"] = int(kv_.get("allyteam", 0))
                t["side"] = kv_.get("side", "")
                t["bonus"] = int(kv_["handicap"]) if kv_.get("handicap", "").isdigit() else None
        for name, kv_ in secs.items():
            if re.fullmatch(r"ai\d+", name) and kv_.get("team", "").isdigit():
                t = teams.setdefault(int(kv_["team"]), {"ally": 0, "side": ""})
                t["ai"] = kv_.get("shortname") or kv_.get("name")
                t["profile"] = kv_.get("profile")
        break
    return teams


def sides(teams):
    """The two sides of the page: `us`, the ally team of team 0 (the harness's first AI), and `them`, everyone else;
    each named by who plays it ("Anarva ×8 · Armada", "BARb hard aggressive · Cortex"). An opponent AI is named with its
    level, or as not recorded: the page said only "BARb" (owner, 2026-12-25: "why doesnt it say on the page what barb
    it is") and its bonus. `short`, the charts' name for a side, leaves both out."""
    if not teams:
        return {"us": {"name": "Anarva", "short": "Anarva", "teams": [0]},
                "them": {"name": "enemy", "short": "enemy", "teams": [1]}}
    a0 = teams.get(0, {}).get("ally", 0)
    out = {}
    for key, members in (("us", [t for t, v in teams.items() if v.get("ally") == a0]),
                         ("them", [t for t, v in teams.items() if v.get("ally") != a0])):
        who, full = {}, {}
        for t in members:
            ai = teams[t].get("ai")
            n = ai or "player"
            who[n] = who.get(n, 0) + 1
            if ai and not ai.lower().startswith("anarv"):
                n += " " + (teams[t].get("profile") or "(level not recorded)").replace("_", " ")
                # the lobby's bonus, "+0%" too: a win over BARb with none is another thing (owner, 2026-12-30: "make sure to display the
                # bonus % on the page too"); a script that names none tells none
                n += "" if teams[t].get("bonus") is None else f" +{teams[t]['bonus']}%"
            elif teams[t].get("bonus"):
                n += f" +{teams[t]['bonus']}%"
            full[n] = full.get(n, 0) + 1
        fac = sorted({teams[t].get("side") for t in members if teams[t].get("side")})
        told = lambda d: " + ".join(f"{n} ×{c}" if c > 1 else n for n, c in sorted(d.items())) or ("Anarva" if key == "us" else "enemy")
        out[key] = {"name": told(full) + (" · " + "/".join(fac) if fac else ""), "short": told(who), "teams": sorted(members)}
    return out


def side(g):
    """One team's stats from the groups of a STAT or SER line: (frame, team, {stat: value})."""
    v = {"army": int(g[2]), "static": int(g[3]), "minc": float(g[4]), "einc": int(g[5]),
         "m": int(g[6]), "msto": int(g[7]), "e": int(g[8]), "esto": int(g[9]),
         "killed": int(g[10]), "lost": int(g[11])}
    for k, x in re.findall(r"\b(\w+)=(-?[\d.]+)(?=\s|$)", g[12] or ""):
        if k in MORE:
            v[k] = float(x)
    return int(g[0]), int(g[1]), v


_PROG = {}   # PROGRESS.md as last read: {"at": its time and size, "text": ...}


def notes(run):
    """The notes kept on a game: the spectator's (docs/spectator/<run>.md) and ours from PROGRESS.md: every section whose
    heading names the run, alone or in a range ("### rs209-211"), else every entry of a list or paragraph that names it.
    Runs were called rs<N> when this was written and only those were looked for: v1a81's notes were never found."""
    out = {"spectator": "", "ours": ""}
    if not run:
        return out
    sp = os.path.join(ROOT, "docs", "spectator", run + ".md")
    if os.path.exists(sp):
        with open(sp, encoding="utf-8", errors="replace") as fh:
            out["spectator"] = fh.read()
    pg = os.path.join(ROOT, "PROGRESS.md")
    try:
        st = os.stat(pg)
        if _PROG.get("at") != (st.st_mtime_ns, st.st_size):
            with open(pg, encoding="utf-8", errors="replace") as fh:
                _PROG.update(text=fh.read(), at=(st.st_mtime_ns, st.st_size))
    except OSError:
        return out
    out["ours"] = notes_in(_PROG["text"], run)
    return out


def notes_in(text, run):
    m = re.match(r"(.*?)(\d+)$", run)
    pre, want = (m.group(1), int(m.group(2))) if m else (run, None)
    p, one = re.escape(pre), re.compile(r"(?<![\w/])" + re.escape(run) + r"(?!\w)")

    def names(s):
        if one.search(s):
            return True
        return want is not None and any(int(a) <= want <= int(b) for a, b in
                                        re.findall(r"(?<![\w/])%s(\d+)\s*[-–]\s*(?:%s)?(\d+)(?!\w)" % (p, p), s))

    parts = []
    for m in re.finditer(r"^(#{2,4}) ([^\n]*)\n", text, re.M):
        if names(m.group(2)):
            nxt = re.compile(r"^#{2,%d} " % len(m.group(1)), re.M).search(text, m.end())
            parts.append(text[m.start():nxt.start() if nxt else len(text)].strip())
    if not parts:
        parts = [b.strip() for b in re.split(r"\n\s*\n|\n(?=[-*] |#)", text) if one.search(b)][:12]
    return "\n\n".join(parts)


_DEFS = {}   # unit name -> build power of a builder or lab, from the deep capture's unit defs (read once)


def buildpower():
    if not _DEFS:
        db = deepdb()
        if db:
            for n, bp in db.execute("SELECT name, buildpower FROM unitdefs"):
                if (bp or 0) > 0:
                    _DEFS[n] = float(bp)
            db.close()
        _DEFS.setdefault("", 0.0)
    return _DEFS


def fallback(run, per, teams, n_anv):
    """Stats an older game's team lines lack (the harness logs them from 2026-12-08 on), worked out from what it did
    record, into `per` where a team's line has none. Each is a fact recorded, never a guess:
      bp       the build power standing: every finished unit of the unit history (live_units_hist.txt, or the deep
               capture) whose def builds, at its def's build power (runs/replays_deep.db unitdefs)
      conv_cap the converters' capacity in energy/s, as each Anarva team logged it in its `[ANV-SIM] conv=` (its own
               infolog: infolog.txt for team 0, infolog_t<N>.txt for team N; the one log of several Anarvas is not
               told apart, so team 0 only when it is the only Anarva or the per-team logs exist)
    Returns where each such stat came from (the page names it)."""
    src = {}
    have = lambda k: any(k in v for tv in per.values() for v in tv.values())  # noqa: E731
    for k in MORE:
        if have(k):
            src[k] = "harness"
    if not have("bp") and per:
        H = history(run)
        defs = buildpower()
        bpk = [defs.get(k[1], 0.0) for k in H["kinds"]]

        def standing(i):
            tb = {}
            for k, _x, _z, _hp, built in H["snaps"][i]:
                if bpk[k] and built >= 100:
                    t = H["kinds"][k][0]
                    tb[t] = tb.get(t, 0.0) + bpk[k]
            return tb
        n = 0
        for f, tb in (per_snap(run, "bp", H, standing) if len(defs) > 1 else {}).items():
            for t, v in per.get(f, {}).items():
                if "bp" not in v:
                    v["bp"] = tb.get(t, 0.0)
                    n += 1
        if n:
            src["bp"] = "unit history x unit defs"
    if not have("conv_cap"):
        base = os.path.join(RUNS, *run.split("/"), "g00")
        n = 0
        for t, tv in teams.items():
            if not (tv.get("ai") or "").lower().startswith("anarv"):
                continue
            log = game(run).log
            # (team 0's own too, where the log in hand is everybody's)
            apart = t or game(run).at.endswith("infolog_all.txt")
            if apart:
                path = os.path.join(base, f"infolog_t{t}.txt" if t else "infolog.txt")
                if not os.path.exists(path):
                    continue
                log = game(run).files.setdefault(path, [Log(path)])[0]
                log.feed()
            elif n_anv > 1 and not os.path.exists(os.path.join(base, "infolog_t1.txt")):
                continue
            for f, c in log.all(r"\[ANV-SIM\] f=(\d+) [^\n]*? conv=(-?[\d.]+)/", "ANV-SIM"):
                v = per.get(int(f), {}).get(t)
                if v is not None and "conv_cap" not in v:
                    v["conv_cap"] = max(0.0, float(c))
                    n += 1
            if apart:
                log.settle()
        if n:
            src["conv_cap"] = "[ANV-SIM] conv= (Anarva's own reading)"
    return src


_RANGE = {}  # unit name -> its longest weapon's range, from the deep capture's weapon defs (read once)


def stockpiled(folder):
    """The weapons fired from a stock of missiles built one by one (nuclear and anti-nuclear missiles, Juno...), named as
    the deep capture names them, `<unit>_<weapon>`, from the game's own unit files. They hold no ground by standing there:
    an anti-nuke's missile has a range of 72,000, and one covered the whole map (v1a164, 2026-12-26)."""
    out = set()
    for at, _, files in os.walk(folder):
        for fn in files:
            if not fn.endswith(".lua"):
                continue
            with open(os.path.join(at, fn), encoding="utf-8", errors="replace") as fh:
                text = fh.read()
            if "stockpile" not in text:
                continue
            path = []   # the tables we are inside of
            for line in text.splitlines():
                m = re.match(r"\s*\[?[\"']?(\w+)[\"']?\]?\s*=\s*\{", line)
                if re.match(r"\s*stockpile\s*=\s*(true|1)\b", line) and "weapondefs" in path:
                    out.add(f"{fn[:-4]}_{path[path.index('weapondefs') + 1]}")
                opened, shut = line.count("{"), line.count("}")
                path += ([m.group(1)] if m else []) + ["{"] * (opened - bool(m))
                if shut:
                    del path[-shut:]
    return out


def ranges():
    """Each unit def's longest gun, by name; weapons that hit nothing and missiles from a stock (`stockpiled`) left out."""
    if not _RANGE:
        db = deepdb()
        if db:
            stock = stockpiled(os.path.join(ROOT, "ref", "game", "units"))
            for n, w, r in db.execute("SELECT unit, weapon, range FROM weapondefs WHERE damage > 0"):
                if (r or 0) > 0 and w not in stock:
                    _RANGE[n] = max(_RANGE.get(n, 0.0), float(r))
            db.close()
        _RANGE.setdefault("", 0.0)
    return _RANGE


# every reach the page covers, in the order the harness writes them as columns 3-12 of live_names.txt; `water` ones
# count a share of the map's water (sonar hears, and sonar jammers hide, only there), the rest a share of the map
REACH = ("radar", "sonar", "jam", "sjam", "seis", "sight", "asight", "shield", "anuke", "aa")
WATER = ("sonar", "sjam")
_SENS = Kept(12)  # run -> (its own list's time and size, {unit name: {reach: elmos, or None where unknown}}, where they came from)


def sensors(run):
    """Each unit def's reach (elmos), static facts: from the run's live_names.txt (the harness writes them from
    2026-12-08), else the newest game's list that has them (the defs are the game's, the same in every run of one
    version), else what the replay capture holds (runs/replays_deep.db unitdefs: radar and sight; the rest unknown)."""
    rel = ("g00", "LuaUI", "Config", "live_names.txt")
    own = os.path.join(RUNS, *run.split("/"), *rel)
    at, hit = _mark(own), _SENS.get(run)
    if hit and hit[0] == at:
        return hit[1:]
    best, width = {}, 0
    for p in [own] + [os.path.join(RUNS, n, *rel) for n in REAL.newest()]:
        got, w = {}, 0
        try:
            with open(p, encoding="utf-8", errors="replace") as fh:
                for ln in fh:
                    c = ln.rstrip("\n").split("\t")
                    if len(c) >= 4:
                        got[c[0]] = {k: float(c[2 + i] or 0) if 2 + i < len(c) else None for i, k in enumerate(REACH)}
                        w = max(w, len(c))
        except OSError:
            continue
        if w > width:
            best, width = got, w
        if width >= 2 + len(REACH):
            break
    if best:
        _SENS[run] = (at, best, "unit history x the game's unit defs (live_names.txt)")
        return _SENS[run][1:]
    db = deepdb()
    if db:
        best = {n: dict({k: None for k in REACH}, radar=float(r or 0), sight=float(s or 0))
                for n, r, s in db.execute("SELECT name, radar, sight FROM unitdefs")}
        db.close()
    _SENS[run] = (at, best, "unit history x the replay capture's unit defs (radar and sight only)")
    return _SENS[run][1:]


def reach_of(run, codes):
    """{unit code: [radar, sonar, jammer, sonar jammer, anti-nuke]} of the kinds in `codes` that have any of them, in elmos (0 where the
    kind has none or it is unknown): what the page's map layers *Radar*, *Jammers* and *Anti-nuke* are drawn from (owner,
    2026-12-27: "on the site radar coverage and jammer coverage are not displayed"; 2026-12-28: "add display of antinuke
    coverage to the page")"""
    s = sensors(run)[0]
    got = {c: [round((s.get(c) or {}).get(k) or 0) for k in ("radar", "sonar", "jam", "sjam", "anuke")] for c in codes}
    return {c: v for c, v in got.items() if any(v)}


def has_water(run):
    try:
        return any(h < 0 for row in ground(run)["h"] for h in row)
    except (OSError, ValueError, IndexError):
        return False


_GROUND = Kept(8)   # map file -> (its time and size, the ground)
_CELLS = Kept(4)    # map file -> its Cells


class Cells:
    """The ground inside any of many circles, each counted once, on a grid of cells kept as the bits of one number: a
    circle is a number too, laid over by one shift and one OR, however many cover the same ground. `union_area` summed
    the merged spans of every row and took 16 of the 20 s it took to open v1a83; this gives the same share of the map
    to within a point of a hundred (`CoverTests` in tool_tests.py) in a fraction of it."""

    STEP = 32   # elmos a cell

    def __init__(self, g):
        s = self.STEP
        self.w, self.h = max(1, math.ceil(g["x"] / s)), max(1, math.ceil(g["z"] / s))
        self.whole = math.hypot(g["x"], g["z"])      # a reach this long covers all of the map from any place on it
        self.pad = math.ceil(self.whole / s) + 1     # empty cells each side of a row: a circle over the edge stays in its row
        self.row = self.w + 2 * self.pad
        self.map = self._mask(lambda i, j: True)
        gs, grid = g["step"], g["h"]

        def wet(i, j):
            r = grid[min(len(grid) - 1, int((j + 0.5) * s // gs))]
            return r[min(len(r) - 1, int((i + 0.5) * s // gs))] < 0
        self.water = self._mask(wet) if any(h < 0 for r in grid for h in r) else 0
        self.shape = {}   # radius -> (its cells to each side, its circle): one per reach of a unit def

    def _mask(self, keep):
        out = 0
        for j in range(self.h):
            out |= int("".join("1" if keep(i, j) else "0" for i in reversed(range(self.w))), 2) << (j * self.row + self.pad)
        return out

    def circle(self, r):
        c = self.shape.get(r)
        if c is None:
            n, bits = int(r // self.STEP), 0
            for dj in range(-n, n + 1):
                k = int(max(0.0, r * r - (dj * self.STEP) ** 2) ** 0.5 / self.STEP)
                bits |= ((1 << (2 * k + 1)) - 1) << ((dj + n) * self.row + n - k)
            c = self.shape[r] = (n, bits)
        return c

    def share(self, discs, of=None):
        """% of the map (or of `of`: the water) inside any of the circles [(x, z, r)]."""
        of, out = self.map if of is None else of, 0
        for i, j, r in {(int(x // self.STEP), int(z // self.STEP), r) for x, z, r in discs}:
            if r >= self.whole:
                return 100.0
            n, bits = self.circle(r)
            at = (j - n) * self.row + self.pad + i - n
            out |= bits << at if at >= 0 else bits >> -at
        return 100 * (out & of).bit_count() / max(1, of.bit_count())


def coverage(run, pts, sd):
    """Each side's reach, ground counted once (owner, 2026-12-08: "non overlapping area coverage chart for units and
    towers" / "add Area covered: Radars/Sonars" / "add jammer coverage too (from both units and jammer buildings) and
    plasma shield coverage, antinuke coverage and any other coverages"), from the unit history every 5 s
    (live_units_hist.txt or the deep capture), finished units only:
      cov, cov_u, cov_t  map control (owner, 2026-12-26: "SUM OF ALL RANGE COVERED BY UNITS AS A PERCENTAGE OF THE WHOLE
                         MAP (WITHOUT OVERLAP)"): the longest gun of an armed unit or tower, of a mobile one, of a tower
                         (weapondefs in runs/replays_deep.db)
      cov_<reach>        each reach of REACH (sensors()): radar, jammers (units and buildings alike), seismic, sight,
                         air sight, plasma shields, anti-nuke, anti-air, as a share of the map; sonar and sonar jammers
                         as a share of its water
    A reach whose ranges this game can't know, or a water reach on a map without water, is left out (the page says
    why). A game with no unit history or no map file has none."""
    path = mapfile(run)
    H, rng = history(run), ranges()
    if not path or not H["src"] or len(rng) < 2:
        return False
    try:
        g = ground(run)
        cells = _CELLS.get(path)
        if cells is None:
            cells = _CELLS[path] = Cells(g)
    except (OSError, ValueError, IndexError):   # the map file is still being written
        return False
    side = {t: k for k, v in sd.items() for t in v["teams"]}
    kr = [(side.get(k[0]), rng.get(k[1], 0.0), not (k[3] & 1)) for k in H["kinds"]]
    sens = sensors(run)[0]
    known = [r for r in REACH if any(v.get(r) is not None for v in sens.values())]
    ks = [[(r, (sens.get(k[1]) or {}).get(r) or 0.0) for r in known] for k in H["kinds"]]

    def reach(i):
        d, out = {}, {}
        for k, x, z, _hp, built in H["snaps"][i]:
            sk, r, tower = kr[k]
            if not sk or built < 100:
                continue
            if r > 0:
                d.setdefault((sk, tower), []).append((x, z, r))
            for name, rr in ks[k]:
                if rr > 0:
                    d.setdefault((sk, name), []).append((x, z, rr))
        for sk in sd:
            u, t = d.get((sk, False), []), d.get((sk, True), [])
            v = {"cov_u": cells.share(u), "cov_t": cells.share(t), "cov": cells.share(u + t)}
            for name in known:
                if name not in WATER:
                    v["cov_" + name] = cells.share(d.get((sk, name), []))
                elif cells.water:
                    v["cov_" + name] = cells.share(d.get((sk, name), []), cells.water)
            out[sk] = v
        return out

    got = per_snap(run, "cov", H, reach, pts)
    for f, sv in got.items():
        for sk, v in sv.items():
            if sk in pts.get(f, {}):
                pts[f][sk].update(v)
    return bool(got)


def forward(run, pts, sd, starts):
    """`fwd` of each side at every chart point: the share of its army's metal (finished armed units that move, no builders)
    on the other side's half, nearer the middle of their starts than of its own. v1a165, 2026-12-26 (Salt Reef): from
    23:00 to 34:00 our army was the heavier one with none of it past the middle, and more than half of theirs was. Whether
    units stand or walk doesn't tell it: over a whole minute ours stood no more than theirs (11% and 12%), they walked
    back and forth at home."""
    H, F = history(run), deffacts()
    at = {k: [starts[t] for t in v["teams"] if t in starts] for k, v in sd.items()}
    if not H["src"] or not F or not (at.get("us") and at.get("them")):
        return False
    mid = {k: (sum(p[0] for p in ps) / len(ps), sum(p[1] for p in ps) / len(ps)) for k, ps in at.items()}
    side = {t: k for k, v in sd.items() for t in v["teams"]}
    # flags of a kind: 1 moves, 2 armed, 8 builds
    ks = [(side.get(k[0]), (F.get(k[1]) or {}).get("cost") or 0) if k[3] & 11 == 3 else (None, 0) for k in H["kinds"]]

    def share(i):
        got = {k: [0, 0] for k in mid}
        for k, x, z, _hp, built in H["snaps"][i]:
            sk, m = ks[k]
            if sk in got and built >= 100:
                got[sk][0] += m
                other = mid["them" if sk == "us" else "us"]
                if math.dist((x, z), other) < math.dist((x, z), mid[sk]):
                    got[sk][1] += m
        return {k: {"fwd": round(100 * a / m, 1)} for k, (m, a) in got.items() if m}

    got = per_snap(run, "fwd", H, share, pts)
    for f, sv in got.items():
        for sk, v in sv.items():
            if sk in pts.get(f, {}):
                pts[f][sk].update(v)
    return bool(got)


def derive(rows):
    """Each side's stats read from others, per chart point: energy per metal of income, the build power in use (the
    average between two points from the summed seconds, else the reading at the point) and its share of what stands."""
    prev = {}
    for p in rows:
        for k in ("us", "them"):
            o = p.get(k)
            if not o:
                continue
            if o.get("minc", 0) > 0:
                o["eratio"] = o["einc"] / o["minc"]
            q = prev.get(k)
            if q and "bp_used_s" in o and "bp_used_s" in q and p["t"] > q[0]:
                o["bpu"] = (o["bp_used_s"] - q[1]["bp_used_s"]) / (p["t"] - q[0])
            elif "bp_used" in o:
                o["bpu"] = o["bp_used"]
            if "bpu" in o and o.get("bp", 0) > 0:
                o["bpshare"] = min(100.0, 100 * o["bpu"] / o["bp"])
            prev[k] = (p["t"], o)


def sims():
    """The games played in memory (`examples/play.rs` into runs/sim/<name>), newest first, as `sim/<name>` (owner,
    2026-12-08: "the simulations should be represented on the web interface, separate tab?")."""
    return ["sim/" + n for n in SIMS.newest()[:40]]


GAMES_PER_VERSION = 4   # owner, 2026-12-17: "yes you should play one version at least 4 times, set it in stone" (CLAUDE.md)


def _commit(path):
    """The commit a real run played (`runs/<run>/code.json`, written by swing.py)."""
    try:
        with open(os.path.join(path, "code.json"), encoding="utf-8") as fh:
            return (json.load(fh).get("commit") or "")[:7] or None
    except (OSError, ValueError, AttributeError):
        return None


def _sim_version(name):
    """An in-memory game's version and seed from its folder's name: `seed_<version>_<seed>` or `<version>_<seed>`
    (play.rs runs named by the seed loop, e.g. seed_od63_7, cal4_0); a name without a seed is a version of one game."""
    m = re.match(r"^(?:seed_)?(.+?)_(\d+)$", name)
    return (m.group(1), int(m.group(2))) if m else (name, None)


def version(run):
    """This run's version and every game it has played, so no version is judged on fewer than 4 games (owner,
    2026-12-17: "yes you should play one version at least 4 times, set it in stone"; "make the new rule somehow
    reflect on http://localhost:8790/"). A version in memory is its build (the folders' common name, seeds after the
    last `_`); a real one is its commit (`code.json`). `compared`: every other version in memory that played the same
    seeds, with the seeds both played: a comparison holds only over 4 or more shared seeds (od62 against od63 over
    seeds 0-9: a 0.73 trade against 0.78, but one loss against four). On the page the *Version* card; in the API
    `/api/view/version`; a version short of 4 games is a flag."""
    if not run:
        return None
    if run.startswith("sim/"):
        ver, _seed = _sim_version(run[4:])
        by = {}
        for nm, v in SIMS.scan().items():
            if v["log"]:
                name, sd_ = _sim_version(nm)
                by.setdefault(name, []).append((sd_, "sim/" + nm))
        mine = sorted(by.get(ver, []), key=lambda x: (x[0] is None, x[0] or 0))
        seeds = {x[0] for x in mine if x[0] is not None}
        compared = []
        for v, gs in by.items():
            common = sorted(seeds & {x[0] for x in gs if x[0] is not None})
            if v != ver and common:
                compared.append({"version": v, "seeds": common, "n": len(common),
                                 "ok": len(common) >= GAMES_PER_VERSION})
        compared.sort(key=lambda c: -c["n"])
        games = [{"run": r, "seed": sd_, "result": outcome(r)} for sd_, r in mine]
        kind = "memory"
    else:
        every = REAL.scan()
        ver = (every.get(run) or {}).get("commit")
        if not ver:
            return {"version": None, "kind": "real", "games": [], "n": 0, "need": GAMES_PER_VERSION, "ok": False,
                    "compared": [], "why": "no code.json: the commit it played is unknown"}
        games = [{"run": r, "seed": None, "result": outcome(r)} for r in sorted(every) if every[r]["commit"] == ver]
        compared = []
        kind = "real"
    done = [g for g in games if g["result"]]
    return {"version": ver, "kind": kind, "games": games, "n": len(done), "playing": len(games) - len(done),
            "need": GAMES_PER_VERSION, "ok": len(done) >= GAMES_PER_VERSION,
            "wins": sum(g["result"] == "win" for g in done), "losses": sum(g["result"] == "loss" for g in done),
            "compared": compared}


_MEMO = Kept(12)     # run -> (stamp, data): what every route of the page and the API answers from
_BUSY = {}           # runs being worked out in the background -> (when it began, set when it is done)
_LOCK = threading.Lock()
WARM = 10            # the newest real games worked out ahead of the page (`warm`)
FORM = "v20"          # the form of the kept copies: an older one is worked out again


def keepdir(run):
    """Where a run's worked-out views are kept: beside its other overview output, or under `--cache`."""
    return os.path.join(CACHE, *run.split("/")) if CACHE else os.path.join(RUNS, *run.split("/"), "overview")


def keep(run, name, obj):
    """Keep `obj` as a run's `name` for the next start of the server; a folder that can't be written is no fault."""
    if not os.path.isdir(os.path.join(RUNS, *run.split("/"))):
        return
    p = os.path.join(keepdir(run), name)
    try:
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p + ".tmp", "wb") as fh:
            pickle.dump((FORM, obj), fh, protocol=pickle.HIGHEST_PROTOCOL)
        os.replace(p + ".tmp", p)
    except OSError:
        pass


def kept(run, name):
    try:
        with open(os.path.join(keepdir(run), name), "rb") as fh:
            got = pickle.load(fh)
        return got[1] if isinstance(got, tuple) and len(got) == 2 and got[0] == FORM else None
    except Exception:  # none, half written, or of another form: worked out again
        return None


def _mark(p):
    try:
        st = os.stat(p)
        return p, st.st_mtime_ns, st.st_size
    except OSError:
        return None


_SAME = Kept(64)   # map -> (the databases' times, its 1v1 winners)


def same_map(mapn):
    """The 1v1 winners on this map in the replay library: ((replay id, team, player, minutes, in the deep capture), ...).
    The only yardstick there is (CLAUDE.md, "Compare with players": the same map): a map with none has none, and the page
    says so. Before 2026-12-23 every 1v1 winner of the library stood in for them, on other maps (v1a84, AcidicQuarry)."""
    at = tuple(_mark(os.path.join(RUNS, n)) for n in ("replays.db", "replays_deep.db"))
    hit = _SAME.get(mapn)
    if hit and hit[0] == at:
        return hit[1]
    rows, db, deep = [], replaydb() if mapn else None, None
    if db:
        try:
            rows = db.execute("SELECT r.id, t.team, t.name, r.minutes FROM replays r JOIN teams t ON t.replay_id = r.id "
                              "WHERE r.file LIKE '1v1/%' AND t.won = 1 AND r.map = ?", (mapn,)).fetchall()
            deep = deepdb() if rows else None
            rows = [(*r, bool(deep and deep.execute("SELECT 1 FROM d_unit WHERE replay_id = ? LIMIT 1", (r[0],)).fetchone()))
                    for r in rows]
        except sqlite3.OperationalError:   # the analyzer is writing it: asked again
            return hit[1] if hit else ()
        finally:
            db.close()
            if deep:
                deep.close()
    _SAME[mapn] = (at, tuple(rows))
    return _SAME[mapn][1]


def same_map_text(mapn):
    """Which players the numbers stand beside, in words."""
    n = len(same_map(mapn))
    return f"the only 1v1 winner on {mapn}" if n == 1 else f"the {n} 1v1 winners on {mapn}" if n else \
        f"no 1v1 on {mapn or 'this map'} in our replay library: nothing to compare with"


_CAPTURED = Kept(64)   # run -> (the deep recordings' mark, whether the run is in them)


def captured(run):
    """Whether a real game's orders are in the deep recordings (`game_view.py capture`, made after the game): the view kept
    before that has no orders in it (`churn`: `one`), so it is worked out again. Asked again only when the file changed."""
    deep = os.path.join(ROOT, "runs", "replays_deep.db")
    now, was = _mark(deep), _CAPTURED.get(run)
    if was and (was[0] == now or was[1]):
        return was[1]
    try:
        c = sqlite3.connect(f"file:{deep}?mode=ro", uri=True)
        try:
            got = c.execute("select 1 from d_cmd where replay_id=? limit 1", (f"ours-{run}",)).fetchone() is not None
        finally:
            c.close()
    except sqlite3.Error:
        got = False
    _CAPTURED[run] = (now, got)
    return got


# the code this process runs, marked as it starts. Marked anew at each look, a server started before an edit kept its old
# answer as the new code's: v1a113 stayed "Lost at 16:23" after the fix (2026-12-25)
CODE = tuple(_mark(os.path.join(os.path.dirname(os.path.abspath(__file__)), f)) for f in ("live.py", "game_files.py", "indicators.py"))


def stamp(run):
    """What a run's views are worked out from, as (path, mtime, size): the run's own files, the code (CODE), the asks of the
    issues and the same-map winners. A view is worked out again only when one of these changed: a live game's as its log
    grows, a finished game's never. The notes, the run lists and the gates are laid over it when it is answered (dress()):
    before 2026-12-23 they were in here, and one new run folder worked every finished game out again, its gates too."""
    base = os.path.join(RUNS, *(run or "-").split("/"))
    out = [CODE, _mark(os.path.join(ROOT, "docs", "issues_manual.json")),
           _mark(base + ".swing.txt"), same_map(mapname(run)), captured(run)]
    for d, names in ((base, None), (os.path.join(base, "g00"), None), (os.path.join(base, "g00", "LuaUI", "Config"), "live_")):
        try:
            files = sorted(e.name for e in os.scandir(d) if e.is_file())
        except OSError:
            continue
        out += [_mark(os.path.join(d, f)) for f in files
                if (f.startswith(names) if names else f.endswith((".txt", ".json")))]
    return tuple(out)


def playing(run):
    """Whether a run is still being played: no result, and its log written in the last minute."""
    try:
        return outcome(run) is None and time.time() - os.path.getmtime(os.path.join(RUNS, *run.split("/"), "g00", "infolog.txt")) < 60
    except OSError:
        return False


def memo(run, patience=1.5):
    """(data, flags) of a run, worked out once per change of its inputs (stamp()); kept in memory and, when the game is
    over, in its overview folder for the next start of the server.
    A run already worked out whose files changed (a live game: every second) is worked out again in the background, one at
    a time, and answers within `patience` seconds with what there is: g8v8b at 6:00 (a 63 MB log) took 70 s, every poll
    began it again, and the page waited forever and never played (owner, 2026-12-10: "live replay loads 10 hours and
    doesnt even play").
    A run never worked out is begun the same way, and answers `building` with the seconds since it began (owner,
    2026-12-19: "the website response is complete garbage" / "10 hours wait")."""
    run = run or ((runs() + sims()) or [None])[0]
    if not run:
        return _data(None), []
    got, st = _MEMO.get(run), stamp(run)
    if not got:
        got = kept(run, "live_data.pkl")
        if got:
            _MEMO[run] = got
    if not (got and got[0] == st):
        with _LOCK:
            start = run not in _BUSY
            if start:
                _BUSY[run] = (time.time(), threading.Event())
            began, done = _BUSY[run]
        if start:
            def again():
                try:
                    _memo(run)
                finally:
                    with _LOCK:
                        _BUSY.pop(run, None)
                    done.set()
            threading.Thread(target=again, daemon=True).start()
        done.wait(patience)
        got = _MEMO.get(run) or got
        if not got:
            return {"run": run, "building": "working out %s for the first time: %.0f s so far (the page asks again)"
                    % (run, time.time() - began)}, []
    return dress(run, got)


def _memo(run):
    """A run's views as its files stand now, worked out by one thread at a time."""
    with game(run).lock:
        st = stamp(run)
        got = _MEMO.get(run) or kept(run, "live_data.pkl")
        if not (got and got[0] == st):
            got = (st, _data(run))
            if got[1].get("result"):
                keep(run, "live_data.pkl", got)
        _MEMO[run] = got
        return got


_DRESSED = Kept(12)   # run -> (what was laid over, data, flags, its mark)


def dress(run, got, gates=None):
    """A run's views with what changes apart from the game laid over them: the run lists, their results and which of them
    are being played now, the version's other games, the notes, whether it is still being played, and its gates as last judged; and the flags read off it all."""
    st, D = got
    names = runs() + sims()
    if run not in names:   # an older run asked for by name stays in the list
        names.append(run)
    over = {"runs": names, "maps": {r: mapname(r) for r in names}, "outcomes": {r: outcome(r) for r in names},
            "live": [r for r in names if not r.startswith("sim/") and playing(r)]}
    if D.get("status") != "no log":
        over.update(version=version(run), notes=notes(run), gates=gates or gates_kept(run),
                    measured=question_counts.load())   # the replayed counts: a new one works no finished game out again
        if D["status"] in ("live", "silent"):
            over["status"] = "live" if playing(run) else "silent"
    was = _DRESSED.get(run)
    if was and was[0] == over and was[1] is st:
        return was[2], was[3]
    d = dict(D, **over)
    F = folded(flags(d), d.get("names") or {}) if d.get("status") != "no log" else []
    mark = hashlib.sha1(repr((st, over)).encode()).hexdigest()[:16]
    _DRESSED[run] = (over, st, d, F, mark)
    return d, F


def data(run, wait=False):
    """A run's data. The page asks without waiting (`building` while a first build runs in the background); a tool on the
    command line waits for it and for its gates (`wait`): stances.py and issues.py on a run never worked out read only
    {building, run} and fell over (sim/ha_0, 2026-12-21: KeyError 'stances')."""
    if not wait:
        return memo(run)[0]
    run = run or ((runs() + sims()) or [None])[0]
    if not run:
        return _data(None)
    got = _memo(run)
    return dress(run, got, gate_view(run) if got[1].get("status") != "no log" else None)[0]


def _data(run):
    """Everything worked out from a run's own record. What changes apart from the game (the run lists, the version's other
    games, the notes, the gates) is empty here and laid over it when it is answered: dress()."""
    log = os.path.join(RUNS, *(run or "-").split("/"), "g00", "infolog.txt")
    none = {"live": [], "run": run, "runs": [], "maps": {}, "outcomes": {}}
    if not run or not os.path.exists(log):
        return dict(none, status="no log", pts=[], units=[])
    G = game(run)
    if G.log.feed():   # the run was played again under its name: nothing drawn from the old record holds
        G.files.clear()
        G.snap.clear()
    text, cfg = G.log, G.cfg
    teams = setup(run)
    sd = sides(teams)
    of = {t: k for k, v in sd.items() for t in v["teams"]}
    per = {}  # frame -> team -> its stats (the infolog and live_series hold the same line: kept once)

    def put(f, team, v):
        if f % STEP == 0:
            per.setdefault(f, {})[team] = v

    for g in text.all(STAT.pattern, "HARNESS"):
        put(*side(g))
    ser = G.tail(os.path.join(cfg, "live_series.txt"), dict)
    for got, new in ser[0].parts():
        if new:
            ser[1] = {}
        for m in map(SER.match, got.split("\n")):
            if m:
                f, team, v = side(m.groups())
                if f % STEP == 0:
                    ser[1][f, team] = v
    for (f, team), v in ser[1].items():
        put(f, team, dict(v))   # a copy: fallback() adds to it
    n_anv = sum(1 for v in teams.values() if (v.get("ai") or "").lower().startswith("anarv"))
    statsrc = fallback(run, per, teams, n_anv)
    # each side's stats summed over its teams, at the frames every team of the side reported; a stat summed only where
    # every team of the side has it (a team without it leaves the side's value unknown, shown "-", never 0)
    pts = {}
    for f, tv in per.items():
        p = {"t": f / 30}
        for k, v in sd.items():
            got = [tv[t] for t in v["teams"] if t in tv]
            if got and len(got) == len(v["teams"]):
                keys = set(got[0]).intersection(*got[1:])
                p[k] = {x: sum(g[x] for g in got) for x in keys}
        pts[f] = p
    if coverage(run, pts, sd):
        statsrc.update({k: "unit history x weapon defs" for k in ("cov", "cov_u", "cov_t")})
        for r in REACH:
            k = "cov_" + r
            if any(k in v for p in pts.values() for v in p.values() if isinstance(v, dict)):
                statsrc[k] = sensors(run)[1]
            elif r in WATER and not has_water(run):
                statsrc[k] = "none: no water on this map"
            else:
                statsrc[k] = "none: its ranges are logged by games from 2026-12-08 on; none has run yet"
    # the army's guess of the enemy's army metal, from its estimate note: only when one Anarva plays (the lines of
    # several AIs in one log don't say whose they are)
    for b in [] if n_anv > 1 else text.all(r"f=(\d+)[^\n]*?\[inc=[^\]\n]*?budget=(\d+)", "ANV-ARMY", "ANV-FAC"):
        f = int(b[0]) // STEP * STEP
        if f in pts:
            pts[f]["guess"] = int(b[1])
    rows = [p for _, p in sorted(pts.items()) if "us" in p and "them" in p]
    # the game ends when a team's last commander dies; the blast that follows destroys all that team had and is no
    # fight (owner, 2026-12-01: "endgame stats are broken because everything explodes when you kill commander"). The
    # harness logs `decided` at that moment (rs227 on); before that, a side wiped to nothing marks the blast
    dec, ended = game_files.game_end(*(text.all(p, "HARNESS") for p in game_files.END_LINES))
    if dec:
        rows = [p for p in rows if p["t"] * 30 <= dec]
    else:
        while len(rows) > 1 and any(rows[-1][k]["army"] + rows[-1][k]["static"] == 0 for k in ("us", "them")):
            rows.pop()
    derive(rows)
    totals = []  # each team's last line up to the end of the rows: its totals for the page's table
    end = rows[-1]["t"] * 30 if rows else None
    for t in sorted(of):
        fs = [f for f in per if t in per[f] and (end is None or f <= end)]
        if fs:
            totals.append({"team": t, "side": of[t], "ai": teams.get(t, {}).get("ai") or "player",
                           "faction": teams.get(t, {}).get("side", ""), "t": max(fs) / 30, **per[max(fs)][t]})
    units, uframe = [], 0
    un = os.path.join(cfg, "live_units.txt")
    if os.path.exists(un):
        with open(un, encoding="utf-8", errors="replace") as fh:
            lines = fh.read().splitlines()
        if lines and lines[0].strip().isdigit():
            uframe = int(lines[0])
            for ln in lines[1:]:
                c = ln.split("\t")
                if len(c) == 8:
                    units.append([int(c[0]), c[1], hum(c[1], c[2]), int(c[3]), int(c[4]), int(c[5]), int(c[6]), int(c[7])])
    starts = {int(t): (int(x), int(z)) for t, x, z in text.all(r"\[HARNESS\] start team=(\d+) x=(\d+) z=(\d+)", "HARNESS")}
    if of:  # Gaia and any team outside the two sides
        starts = {t: v for t, v in starts.items() if t in of}
    if forward(run, pts, sd, starts):
        statsrc["fwd"] = "unit history x the sides' starts"
    checks = [c for c, in text.all(r"\[ANV-CHECK\] (t=\d+m[^\n]*)", "ANV-CHECK")[-5:]]
    army = [a[:240] for a, in text.all(r"\[ANV-ARMY\] ([^\n]*)", "ANV-ARMY")[-8:]]
    head = ""
    sw = os.path.join(RUNS, *(run + ".swing.txt").split("/"))
    if os.path.exists(sw):
        with open(sw, encoding="utf-8", errors="replace") as fh:
            sl = fh.read().splitlines()
        # the result first, then where we first fell behind on both; older files said "SWING (played on)" and "no swing
        # stop", which read as a stop that never happened (owner, 2026-12-01: "why does the web interface say swinged?")
        res = [l.strip() for l in sl if l.startswith(("RESULT:", "no swing stop", "CRASH"))]
        fell = [l.strip() for l in sl if l.startswith(("Below the players", "Stopped, below", "Behind on both", "Stopped, behind", "SWING"))]
        fell = [re.sub(r"^SWING at", "Stopped, behind on both at", re.sub(r"^SWING \(played on\) at", "Behind on both from", l)) for l in fell]
        res = [re.sub(r"^no swing stop: (\S+)(.*?)\(winners=([^)]*)\).*", r"RESULT: \1\2(winners=\3)", l) for l in res]
        head = " | ".join(res[:1] + fell[:1])
    dec = decisions(run, text, cfg)
    over = text.all(r"(RESULT)")
    status = "finished" if (over or head) else ("live" if playing(run) else "silent")
    # the result the moment the game ends, from the harness's own line in the infolog (swing.txt holds it only once
    # swing.py's post-game tools are done): win or loss, with the time the last commander died (owner, 2026-12-01: "win/
    # loss should be visible on the web interface if either occur"). Team 0 is ours, as everywhere on this page
    result = None
    rm = text.all(r"\[HARNESS\] RESULT (winners=([\d,]*)|stopped|timeout)", "HARNESS")
    if rm:
        when = f" {ended // 1800}:{ended // 30 % 60:02d}" if ended else ""
        if rm[0][0].startswith("winners"):
            won = [x for x in rm[0][1].split(",") if x]
            mine = str(teams.get(0, {}).get("ally", 0))
            result = ("WIN" if mine in won else ("DRAW" if not won else "LOSS")) + when
        else:
            result = rm[0][0].upper() + when
        status = result
    D = dict(none, status=status, result=result, notes={"spectator": "", "ours": ""}, swing=head, pts=rows, totals=totals,
             statsrc=statsrc, checks=checks, army=army, units=units, uframe=uframe, starts=starts, sides=sd, of=of, boxes=boxes(run),
             anarvas=n_anv, hasmap=mapfile(run) is not None, tiers=tiers(run, sd), dmg=damage(run), kills=destroyed(track_deaths(run), of, lambda k: (deffacts().get(k) or {}).get("cost", 0)),
             wtiers=winner_tiers(mapname(run)), topics=topics(run, sd), stances=stances(run, text, dec["names"]), tape=tape(run),
             issues=issue_view(run, text, rows, result, sd), map=mapname(run), version=None, winners=winners(run), **dec)
    D["own"] = owns(run, text, teams, dec["names"]) if n_anv > 1 else {}
    D["first_labs"] = first_labs(text, D["own"])
    D["reach"] = reach_of(run, sensors(run)[0])
    D["deaths"] = deaths(run, sd, rows)
    D["story"] = story(run, D, D["deaths"])
    D["ind"] = judged_by(run, text, sd, rows[-1]["t"] if rows else None)
    text.settle()
    return D


_TL = {}


def destroyed(rows, side, cost):
    """What each unit type destroyed, as it ran up: [second, killer's team, code, name, how many, their metal], a row each time it grew. `rows`
    the recorder's deaths (`track_deaths`), `side` each team's, `cost` a code's metal; one not finished counts as far as it was built. What
    fell to its own side, or to nobody (reclaimed, blown up by its owner), is no one's. A kind told by its weapon alone ("~") has no team: it
    counts for the other side, as "-" where not even the kind is known. Owner, 2027-01-02: "also no
    damage chart on the live page?": since v1a29's shooters stopped being named, every bar of the damage chart was one unnamed shooter"""
    run, out = {}, []
    for f, t, code, _x, _z, built, kt, kind in rows or ():
        if side.get(kt) == side.get(t) if kt is not None else not (kind or "").startswith("~"):
            continue
        who = (kt if kt is not None else next((o for o in side if side[o] != side.get(t)), None), (kind or "").lstrip("~") or "-")
        m = run.setdefault(who, [0, 0.0])
        m[0] += 1
        m[1] += cost(code) * built / 100
        out.append([f / 30, who[0], who[1], hum(who[1]) if who[1] != "-" else "-", m[0], round(m[1], 1)])
    return out


def techdefs():
    """Each unit def's tech level and whether it is a lab, from runs/replays_deep.db unitdefs (BAR's techlevel)."""
    if not _TL:
        _TL.update({n: (d["tl"], d["fac"], d["static"]) for n, d in deffacts().items()})
    return _TL


def tiers(run, sd):
    """Each side's tier advancement (owner, 2026-12-08: "make a chart on tier advancement (t2, t3) and first unit popped of
    that type (same chart)"): the game second its first lab of tech 2 and of tech 3 stood finished, and its first finished
    mobile unit of that tech, from the unit history (every 5 s, so to within 5 s) x the defs' tech level. Returns
    {side: [[tier, "lab" or "unit", seconds, unit name], ...]} in time order; a step not reached is absent."""
    H, T = history(run), techdefs()
    side = {t: k for k, v in sd.items() for t in v["teams"]}
    kt = [(side.get(k[0]), *T.get(k[1], (1, False, False)), k[1]) for k in H["kinds"]]
    high = {i: (sk, tl, "lab" if fac else "unit", name) for i, (sk, tl, fac, static, name) in enumerate(kt)
            if sk and tl >= 2 and (fac or not static)}

    def seen(i):
        out = {}
        for k, _x, _z, _hp, built in H["snaps"][i]:
            if k in high and built >= 100:
                out.setdefault(high[k][:3], high[k][3])
        return out
    first = {}
    for f, got in per_snap(run, "tiers", H, seen).items():
        for step, name in got.items():
            first.setdefault(step, (f // 30, name))
    return {sk: sorted([[tl, step, t, name] for (s, tl, step), (t, name) in first.items() if s == sk], key=lambda r: r[2])
            for sk in sd}


_GN = {"names": {}, "read": set()}   # in-game names by code, from the newest games' lists, and the lists read for them


def decoy(code):
    """The name of a Decoy Commander by its code, empty for any other unit. The game calls it "Commander" so that a foe is
    fooled; the page isn't one (owner, 2026-12-28, of v1a212's *Commanders, 5*: "wtf is this , a decoy? should be marked
    as one")"""
    m = re.fullmatch(r"(arm|cor|leg)decom(lvl\d+)?", code or "")
    return {"arm": "Armada", "cor": "Cortex", "leg": "Legion"}[m[1]] + " Decoy Commander" if m else ""


def namelist(path):
    """Unit code -> in-game name, from a live_names.txt."""
    out = {}
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                c = ln.rstrip("\n").split("\t")
                if len(c) >= 2:
                    out[c[0]] = decoy(c[0]) or c[1]
    except (OSError, TypeError):
        pass
    return out


def hum(code, human=""):
    """A unit's in-game name. A game played in memory writes the def's code where the harness writes the in-game name
    (the tapes answer `UnitDef_getHumanName` empty, as the engine does; only tapes from 2026-12-23 on hold the names file), so its rows are named from the newest real game's live_names.txt:
    the names are the game's, the same in every run (owner, 2026-12-09: "memory run units dont have proper naming")."""
    if decoy(code):
        return decoy(code)
    if human and human != code:
        return human
    if code not in _GN["names"]:
        # a game without Legion lists no Legion unit (v1a87: 574 names, v1a85: 814), so the lists are read newest first
        # until one has the code, each once; until 2026-12-23 only the newest was, and v1a85's lab read "legaap"
        for n in REAL.newest()[:40]:
            if n not in _GN["read"]:
                got = namelist(os.path.join(RUNS, n, "g00", "LuaUI", "Config", "live_names.txt"))
                if got:   # a game just begun has not written its list yet
                    _GN["read"].add(n)
                    _GN["names"] = {**got, **_GN["names"]}
                if code in got:
                    break
    return _GN["names"].get(code, human or code)


def all_names():
    """Every unit's name by code, for a game that wrote no list of its own (played in memory, or an old one)."""
    hum("")   # no unit's code: every list not read yet is read
    return _GN["names"]


def damage(run):
    """Damage dealt by each unit type (owner, 2026-12-09: "add a new chart: total damage per unit type" / "barchart"),
    from `live_dmg_hist.txt` (the harness widget's `UnitDamaged`, or the memory world's hits: every 5 s, each team's
    running totals per shooter def). Returns the rows that changed from one block to the next, [t, team, name, human
    name, hp, metal], so the totals at any moment are each (team, name)'s last row up to it (`/api/view/dmg?at=m:ss`).
    hp is the health taken off (no overkill); metal is that hp in the hit unit's metal (hp x its metal / its health), as
    the page's damage stats count it. A shooter the engine did not name is "-"."""
    begin = lambda: {"out": [], "last": {}, "f": None}  # noqa: E731
    r = game(run).tail(os.path.join(game(run).cfg, "live_dmg_hist.txt"), begin)
    for text, new in r[0].parts():
        if new:
            r[1] = begin()
        s = r[1]
        for ln in text.split("\n"):
            c = ln.split("\t")
            if len(c) == 1 and c[0].strip().isdigit():
                s["f"] = int(c[0])
            elif len(c) == 5 and s["f"] is not None:
                try:
                    k, v = (int(c[0]), c[1]), (float(c[3]), float(c[4]))
                except ValueError:
                    continue
                if s["last"].get(k) != v:
                    s["last"][k] = v
                    s["out"].append([s["f"] / 30, k[0], c[1], hum(c[1], c[2]), round(v[0]), round(v[1], 1)])
    return list(r[1]["out"])


_WT = Kept(12)


def winner_tiers(mapn):
    """The same steps for the players who won 1v1 on this map (runs/replays.db built: each unit at its finish, with its
    tech level): [[replay id, player, game seconds, [[tier, step, seconds, unit], ...]], ...], none when the library has
    no 1v1 on it; and which set it is, in words. The yardstick for ours, never BARb's (CLAUDE.md)."""
    ws = same_map(mapn)
    if (mapn, ws) not in _WT:
        out, db = [], replaydb() if ws else None
        for rid, team, name, mins, _deep in ws:
            first = {}
            for f, unit, tl, fac, static in db.execute(
                    "SELECT frame, unit, tl, fac, static FROM built WHERE replay_id = ? AND team = ? AND tl >= 2 "
                    "ORDER BY frame", (rid, team)):
                step = "lab" if fac else ("unit" if not static else None)
                if step and (tl, step) not in first:
                    first[(tl, step)] = (f // 30, unit)
            out.append([rid, name, round((mins or 0) * 60), sorted([[tl, s, t, u] for (tl, s), (t, u) in first.items()], key=lambda r: r[2])])
        if db:
            db.close()
        _WT[mapn, ws] = (out, same_map_text(mapn))
    return _WT[mapn, ws]


_WB = Kept(12)


def winner_built(mapn):
    """Every unit the same-map 1v1 winners finished, as [(player, game seconds, [(seconds, unit), ...]), ...] and which
    set it is; read once per map and set of winners."""
    ws = same_map(mapn)
    if (mapn, ws) not in _WB:
        rows, db = [], replaydb() if ws else None
        for rid, team, name, mins, _deep in ws:
            rows.append((name, round((mins or 0) * 60), [(f // 30, u) for f, u in db.execute(
                "SELECT frame, unit FROM built WHERE replay_id = ? AND team = ? ORDER BY frame", (rid, team))]))
        if db:
            db.close()
        _WB[mapn, ws] = (rows, same_map_text(mapn))
    return _WB[mapn, ws]


_WP = Kept(12)


TEAMGAME = "our %d teams are added up here, and a 1v1 winner is one player: nothing fair to compare with"


def winners(run):
    """Each same-map 1v1 winner's own minute-by-minute economy and army, to draw beside ours: {which, players: [{player,
    replay, seconds, rows: [[t, metal income, energy income, army metal, defence metal, extractors], ...]}]}
    (runs/replays.db stats). Empty, and `which` says so, on a map the library has no 1v1 on, and in a team game: four
    teams added up stood beside one player there (2026-12-26)."""
    mapn, mates = mapname(run), len(sides(setup(run))["us"]["teams"])
    if mates > 1:
        return {"which": TEAMGAME % mates, "players": []}
    ws = same_map(mapn)
    if (mapn, ws) not in _WP:
        out, db = [], replaydb() if ws else None
        for rid, team, name, mins, _deep in ws:
            rows = db.execute("SELECT minute, m_inc, e_inc, army, def, mex FROM stats WHERE replay_id = ? AND team = ? "
                              "ORDER BY minute", (rid, team)).fetchall()
            out.append({"player": name, "replay": rid, "seconds": round((mins or 0) * 60),
                        "rows": [[r[0] * 60, *r[1:]] for r in rows]})
        if db:
            db.close()
        _WP[mapn, ws] = {"which": same_map_text(mapn), "players": out}
    return _WP[mapn, ws]


_WALKING = threading.Lock()
_TRACKED = Kept(8)   # run -> [bytes of its track read, the deaths in them]


def track_deaths(run):
    """Every death the recorder wrote (`D` rows of live_track.txt, from v1a163 on), as [frame, team, code, x, z, built %,
    killer's team or None, killer's kind], or None where the game has no track. A running game's file is read on from
    where the last look ended, whole lines only."""
    p = os.path.join(RUNS, *(run or "-").split("/"), "g00", "LuaUI", "Config", "live_track.txt")
    try:
        size = os.path.getsize(p)
    except OSError:
        return None
    at, rows, looks, marks = _TRACKED.get(run) or (0, [], [], [])
    if size < at:   # played again under its name
        at, rows, looks, marks = 0, [], [], []
    if size > at:
        with open(p, "rb") as fh:
            fh.seek(at)
            new = fh.read()
        new = new[:new.rfind(b"\n") + 1]
        rows = list(rows)
        looks = looks + [(int(m[1]), at + m.start()) for m in re.finditer(rb"^F\t(\d+)", new, re.M)]
        for line in new.split(b"\n"):
            if line.startswith(b"D\t"):
                c = line.decode("utf-8", "replace").rstrip("\r").split("\t")
                if len(c) >= 11:
                    rows.append([int(c[1]), int(c[3]), c[4], int(c[5]), int(c[6]), int(c[7]),
                                 int(c[9]) if c[9].isdigit() else None, c[10]])
        _TRACKED[run] = (at + len(new), rows, looks, marks)
    return rows


STILL = 16     # a unit that got less far than this between two looks stands: the recorder's own bound for writing it again
MARK = 60      # the units are kept as they stood at every 60th look (2 minutes), so no time shown is read from the start
FLOW = 600     # walks that begin and end within one square of this size are drawn as one arrow


def walks(run, sec, sd=None):
    """Where both sides' units were really going at `sec`, from the recorder's own rows (`U` of live_track.txt: each
    finished unit's place, order and target, every 2 s), not from what our logs say was decided. Per side: how many
    fighters moved since the look before, how many stood, their metal, and the walks as arrows [kind, x, z, to x, to z,
    units, metal], those that begin and end near each other as one. Owner, 2026-12-26: "this is lackluster as fuck: Losses /
    Our orders / Starts", "you tend to stand passively the whole game". A target the record gives as a building or a wreck
    has no place in it: such walks are counted (`unplaced`), not drawn. The recorder writes a unit again only when it moved,
    was hurt or got another order, so one with no row at this look stands where it was last told, till its death
    (v1a165 28:00: read from one look alone, 26,161 metal of our 70,832 was missing, all of it standing)."""
    if track_deaths(run) is None:
        return {"t": None, "why": "this game has no record of single units"}
    size, _rows, looks, marks = _TRACKED.get(run) or (0, [], [], [])
    i = bisect.bisect_right([f for f, _ in looks], sec * 30) - 1
    if i < 0 or sec * 30 - looks[i][0] > 300:
        return {"t": None, "why": "no look at the units near this time"}
    sd = sd or sides(setup(run))
    side, F, names = {t: k for k, v in sd.items() for t in v["teams"]}, deffacts(), unit_names(run)

    with _WALKING:   # the units at look i: {id: (team, code, x, z, order, target, the last look it moved at)}
        k = min(i // MARK, len(marks))
        now = dict(marks[k - 1]) if k else {}
        j = k * MARK - 1
        with open(os.path.join(RUNS, *run.split("/"), "g00", "LuaUI", "Config", "live_track.txt"), "rb") as fh:
            fh.seek(looks[k * MARK][1])
            text = fh.read((looks[i + 1][1] if i + 1 < len(looks) else size) - looks[k * MARK][1])
        for line in text.decode("utf-8", "replace").splitlines():
            c = line.split("\t")
            if c[0] == "F":
                j += 1
                if j and j % MARK == 0 and len(marks) < j // MARK:
                    marks.append(dict(now))
            elif c[0] == "U" and len(c) >= 9:
                x, z, old = int(c[4]), int(c[5]), now.get(c[1])
                went = old is not None and abs(x - old[2]) + abs(z - old[3]) >= STILL
                now[c[1]] = (int(c[2]), c[3], x, z, c[7], c[8], j if went else old[6] if old else -1)
            elif c[0] == "D" and len(c) > 2 and j < i:   # one that died after the look shown still stood at it
                now.pop(c[2], None)
    out = {k: {"moving": 0, "standing": 0, "moving_m": 0, "standing_m": 0, "unplaced": 0, "arrows": []} for k in ("us", "them")}
    flows = {}
    for (team, code, x, z, order, target, went) in now.values():
        k, f = side.get(team), F.get(code, F[""])
        if k is None:
            continue
        kind = "build" if f["builder"] else "fight" if f["armed"] else "other"
        moved = went == i
        if kind == "fight":
            w = "moving" if moved else "standing"
            out[k][w] += 1
            out[k][w + "_m"] += round(f["cost"])
        if not moved:
            continue
        if target.startswith("#"):
            to = now.get(target[1:])
            to = to and (to[2], to[3])
        else:
            g = re.fullmatch(r"(-?\d+),(-?\d+)", target)
            to = (int(g[1]), int(g[2])) if g and order not in ("90", "125") else None
        if to is None:
            out[k]["unplaced"] += target != "-"
            continue
        if math.hypot(to[0] - x, to[1] - z) <= STILL:
            continue
        flows.setdefault((k, kind, x // FLOW, z // FLOW, to[0] // FLOW, to[1] // FLOW), []).append(
            (x, z, to[0], to[1], f["cost"], names.get(code, code)))
    for (k, kind, *_), rows in flows.items():
        n = len(rows)
        kinds = collections.Counter(r[5] for r in rows).most_common(4)
        out[k]["arrows"].append([kind] + [round(sum(r[j] for r in rows) / n) for j in range(4)] +
                                [n, round(sum(r[4] for r in rows)), ", ".join(f"{c} {nm}" for nm, c in kinds)])
    for v in out.values():
        v["arrows"].sort(key=lambda a: -a[6])
    return dict(out, t=looks[i][0] / 30)


def boxes(run):
    """Both sides' start boxes from the start script, as shares of the map: {side: [left, top, right, bottom]}. How far
    apart a side's teams start in theirs is told from it (owner, 2026-12-26: "the spawn positions barb choeses are well
    distributed unlike yours")."""
    text = ""
    for fn in ("script.txt", "_script.txt"):
        try:
            with open(os.path.join(RUNS, *(run or "-").split("/"), "g00", fn), encoding="utf-8", errors="replace") as fh:
                text = fh.read().lower()
            break
        except OSError:
            continue
    ally = {int(t): int(a) for t, a in re.findall(r"\[team(\d+)\]\s*\{[^}]*?allyteam=(\d+)", text)}
    out = {}
    for a, body in re.findall(r"\[allyteam(\d+)\]\s*\{([^}]*)\}", text):
        v = dict(re.findall(r"startrect(left|top|right|bottom)=([\d.]+)", body))
        if len(v) == 4:
            out["us" if int(a) == ally.get(0, 0) else "them"] = [float(v[k]) for k in ("left", "top", "right", "bottom")]
    return out


def deaths(run, sd, P):
    """Every unit killed, as [t, side, code, name, x, z, metal] and, from the recorder, what killed it: the story's names and places. From the deep capture where
    the game has one (d_unit: who died where, by whom), else from the recorder's own rows (`track_deaths`): finished
    units a foe killed (owner, 2026-12-26: "FIX THE PAGE SHOWING WRONG EXTRACTORS VALUES ETC"; v1a164 at 40:50 the guess
    below named 173 constructors, 156 had been killed). Else guessed from the unit snapshots, which carry no unit ids: a kind
    fewer than 5 s before has lost that many, the ones farthest from any of that kind that are new to their place. A
    building replaced on its spot is not a loss, and no more are named in 10 s than the harness counted killed (`lost_n`):
    those nearest the enemy, since what we take down ourselves goes too. Pairing each unit with one 5 s later named 1,840
    where 18 were killed (v1a85: a swarm of Noctua crosses its own places)."""
    F, side = deffacts(), {t: k for k, v in sd.items() for t in v["teams"]}
    names, got = unit_names(run), None
    db = deepdb()
    if db:
        rid = "ours-" + run.split("/")[-1]
        if not run.startswith("sim/") and db.execute("SELECT 1 FROM d_unit WHERE replay_id = ? LIMIT 1", (rid,)).fetchone():
            got = [[round(f / 30, 1), side[t], d, names.get(d, d), round(x or 0), round(z or 0), round(F.get(d, F[""])["cost"])]
                   for f, t, d, x, z, kt in db.execute(
                       "SELECT died_f, team, def, COALESCE(dx, x), COALESCE(dz, z), killer_team FROM d_unit "
                       "WHERE replay_id = ? AND died_f > 0 ORDER BY died_f", (rid,))
                   if t in side and side.get(kt, side[t]) != side[t]]
        db.close()
    if got is not None:
        return got
    rows = track_deaths(run)
    if rows:
        return [[round(f / 30, 1), side[t], d, names.get(d, d), x, z, round(F.get(d, F[""])["cost"]),
                 names.get(kind.lstrip("~"), kind.lstrip("~"))]
                for f, t, d, x, z, built, kt, kind in rows
                if built >= 100 and t in side and (side.get(kt, side[t]) != side[t] or kt is None and kind[0] == "~")]
    H = history(run)
    K = H["kinds"]

    def gone(i):
        dt = (H["frames"][i] - H["frames"][i - 1]) / 30 if i else 0
        if not 0 < dt <= 15:   # a gap in the record: nothing can be told over it
            return []
        old, new, out, foes = {}, {}, [], {}
        for by, snap in ((old, H["snaps"][i - 1]), (new, H["snaps"][i])):
            for k, x, z, _hp, b in snap:
                if b >= 100:
                    by.setdefault(k, []).append((x, z))
        spots = None
        for k, was in old.items():
            sk, now = side.get(K[k][0]), new.get(k, [])
            fewer = len(was) - len(now)
            if sk is None or fewer <= 0:
                continue
            left = [p for p in was if p not in set(now)]
            if K[k][3] & 1:
                free = [p for p in now if p not in set(was)]
                left.sort(key=lambda p: -min(((p[0] - a) ** 2 + (p[1] - b) ** 2 for a, b in free), default=1e12))
            else:
                if spots is None:
                    spots = [(x, z) for j, x, z, _hp, _b in H["snaps"][i] if not K[j][3] & 1]
                left = [(x, z) for x, z in left if not any(abs(x - a) < 32 and abs(z - c) < 32 for a, c in spots)]
            for x, z in left[:fewer]:
                if sk not in foes:
                    foes[sk] = [p for j, ps in old.items() if side.get(K[j][0], sk) != sk for p in ps]
                near = min(((x - a) ** 2 + (z - b) ** 2 for a, b in foes[sk]), default=1e12)
                out.append(([H["frames"][i] / 30, sk, K[k][1], K[k][2], x, z, round(F.get(K[k][1], F[""])["cost"])], near))
        return out
    every = [d for f in per_snap(run, "deaths", H, gone).values() for d in f]
    if not any("lost_n" in p["us"] for p in P):   # an older run's harness did not count them
        return [d for d, _ in every]
    out, j = [], 0
    for a, b in zip(P, P[1:]):
        while j < len(every) and every[j][0][0] <= a["t"]:
            j += 1
        k = j
        while k < len(every) and every[k][0][0] <= b["t"]:
            k += 1
        for sk in ("us", "them"):
            n = round((b[sk].get("lost_n") or 0) - (a[sk].get("lost_n") or 0))
            out += [d for d, _ in sorted((e for e in every[j:k] if e[0][1] == sk), key=lambda e: e[1])[:max(0, n)]]
        j = k
    return sorted(out, key=lambda d: d[0])


def mmss(t):
    return f"{int(t) // 60}:{int(t) % 60:02d}"


def _few(items, n=3):
    """ "4 Pawn, 2 Grunt, Solar Collector and 5 more": the names of what was lost, the dearest first."""
    by = {}
    for d in items:
        e = by.setdefault(d[3], [0, 0])
        e[0] += 1
        e[1] += d[6]
    top = sorted(by.items(), key=lambda x: -x[1][1])
    out = ", ".join(f"{c} {name}" if c > 1 else name for name, (c, _) in top[:n])
    rest = sum(c for _, (c, _) in top[n:])
    return out + (f" and {rest} more" if rest else "")


SPAN = 60   # seconds: the page's window for one fight, and the shortest lead worth naming


def lead_of(P):
    """Who was ahead over the game, as [[from, to, "us" | "them" | "even"], ...]: a side is ahead while it has both the
    higher metal income (over the last minute, so one reclaimed wreck is no lead) and the larger army; one of each is
    even. A lead under a minute long belongs to the stretch before it."""
    out, j = [], 0
    for i, p in enumerate(P):
        while P[j]["t"] <= p["t"] - SPAN:
            j += 1
        eco = sum(q["us"].get("minc", 0) - q["them"].get("minc", 0) for q in P[j:i + 1])
        arm = p["us"].get("army", 0) - p["them"].get("army", 0)
        who = "us" if eco > 0 and arm > 0 else "them" if eco < 0 and arm < 0 else "even"
        if out and out[-1][2] == who:
            out[-1][1] = p["t"]
        else:
            if out:
                out[-1][1] = p["t"]
            out.append([p["t"], p["t"], who])
    while True:   # the shortest first, until none is under a minute
        short = [s for s in out if s[1] - s[0] < SPAN]
        if not short or len(out) < 2:
            break
        i = out.index(min(short, key=lambda s: s[1] - s[0]))
        j = i - 1 if i else 1
        out[j] = [min(out[i][0], out[j][0]), max(out[i][1], out[j][1]), out[j][2]]
        del out[i]
        merged = [out[0]]
        for s in out[1:]:
            if s[2] == merged[-1][2]:
                merged[-1][1] = s[1]
            else:
                merged.append(s)
        out = merged
    return out


def fights(P, dead, starts, sd):
    """The game's costliest minutes, the metal both sides lost in each (the harness's running totals), none overlapping:
    [{t0, t1, us, them, x, z, area, lost_us, lost_them}], the costliest first, six at most: what a reader can take in."""
    if len(P) < 2:
        return []
    L = [(p["t"], p["us"].get("lost", 0), p["them"].get("lost", 0)) for p in P]
    wins, j = [], 0
    for i, (t, u, v) in enumerate(L):
        while L[j][0] < t - SPAN:
            j += 1
        if i > j:
            wins.append((u - L[j][1] + v - L[j][2], L[j][0], t, u - L[j][1], v - L[j][2]))
    total, out = L[-1][1] + L[-1][2], []
    for m, t0, t1, u, v in sorted(wins, key=lambda w: (-w[0], w[1])):
        if len(out) == 6 or m <= 0 or (out and m * 20 < total):   # under a twentieth of all that was lost decides nothing
            break
        if any(t0 < f["t1"] and t1 > f["t0"] for f in out):
            continue
        ds = [d for d in dead if t0 < d[0] <= t1]
        e = {"t0": t0, "t1": t1, "us": round(u), "them": round(v), "x": None, "z": None, "area": "",
             "lost_us": _few([d for d in ds if d[1] == "us"]), "lost_them": _few([d for d in ds if d[1] == "them"])}
        w = sum(max(1, d[6]) for d in ds)
        if w:   # the place of the most metal lost: the loss with the most lost around it, not the middle of two fights
            c = max(ds, key=lambda d: sum(max(1, o[6]) for o in ds if (o[4] - d[4]) ** 2 + (o[5] - d[5]) ** 2 < 800 ** 2))
            near = [o for o in ds if (o[4] - c[4]) ** 2 + (o[5] - c[5]) ** 2 < 800 ** 2]
            w = sum(max(1, d[6]) for d in near)
            e["x"], e["z"] = (round(sum(d[i] * max(1, d[6]) for d in near) / w) for i in (4, 5))
            e["area"] = area(e["x"], e["z"], starts, sd)
        out.append(e)
    return out


def area(x, z, starts, sd):
    """Where on the map a place is, as a player says it, from how far it lies from the two starts."""
    def dist(k):
        ps = [starts[t] for t in sd[k]["teams"] if t in starts]
        return min((math.hypot(x - a, z - b) for a, b in ps), default=None)
    us, them = dist("us"), dist("them")
    if us is None or them is None or us + them == 0:
        return ""
    s = us / (us + them)
    return "in our base" if s < 0.2 else "in our half" if s < 0.42 else "mid-map" if s <= 0.58 else \
        "in their half" if s <= 0.8 else "in their base"


def story(run, D, dead):
    """The game in a few lines, for the first screen and `/api/view/story`: who is ahead and since when (`head`, `lead`),
    the moments that decided it (`moments`, in time order, each a place to jump to), and the largest problems by the
    metal they cost (`problems`; CLAUDE.md, "Large issues first": rank by metal, work the largest first)."""
    P, sd = D["pts"], D["sides"]
    if not P:
        return {"head": {"text": "No numbers logged yet.", "who": None, "since": None}, "lead": [], "moments": [], "problems": []}
    lead, end = lead_of(P), P[-1]["t"]
    a, b = P[-1]["us"], P[-1]["them"]
    who, since = lead[-1][2], lead[-1][0]
    opp = sd["them"]["short"]
    won = (D.get("result") or "").split(" ")[0]
    k = lambda v: f"{v / 1000:.1f}k" if v >= 1000 else f"{v:.0f}"  # noqa: E731
    if won in ("WIN", "LOSS"):
        w = "us" if won == "WIN" else "them"
        lost = [s for s in lead if s[2] == ("them" if w == "us" else "us")]
        if lead[-1][2] == w:
            text = f"{'We' if w == 'us' else opp} led on metal income and army from {mmss(since)} to the end."
        else:
            text = f"{'We' if w == 'us' else opp} won without a lead on both metal income and army at the end."
        if lost:
            x = max(lost, key=lambda s: s[1] - s[0])
            text += f" {'We' if w == 'them' else opp} had led from {mmss(x[0])} to {mmss(x[1])}."
    elif who == "even":
        more = "the higher metal income" if a.get("minc", 0) > b.get("minc", 0) else "the larger army" if a.get("army", 0) > b.get("army", 0) else None
        text = f"Even since {mmss(since)}: " + (f"we have {more}, {opp} the other." if more else "neither has both the income and the army.")
    else:
        text = (f"{'We are' if who == 'us' else opp + ' is'} ahead since {mmss(since)}: army {k(a.get('army', 0))} against "
                f"{k(b.get('army', 0))} metal, income {a.get('minc', 0):.0f} against {b.get('minc', 0):.0f} a second.")
    F = fights(P, dead, D["starts"], sd)
    moments = []
    for f in F:
        better = "us" if f["them"] > f["us"] else "them"
        moments.append({"t": f["t0"], "t1": f["t1"], "kind": "fight", "side": better, "x": f["x"], "z": f["z"],
                        "title": f"Fight {f['area']}".strip(),
                        "text": f"We lost {f['us']:,} metal" + (f" ({f['lost_us']})" if f["lost_us"] else "") +
                                f"; {opp} lost {f['them']:,}" + (f" ({f['lost_them']})" if f["lost_them"] else "") + "."})
    for s, was in zip(lead[1:], lead):
        if s[2] != "even":
            moments.append({"t": s[0], "t1": s[0], "kind": "lead", "side": s[2], "x": None, "z": None,
                            "title": ("We take" if s[2] == "us" else f"{opp} takes") + " the lead",
                            "text": "Ahead on both metal income and army" + (" to the end." if s is lead[-1] else f" until {mmss(s[1])}.")})
    for sk, rows in (D.get("tiers") or {}).items():
        for tl, step, t, name in rows:
            if step == "lab" and t <= end:
                moments.append({"t": t, "t1": t, "kind": "tier", "side": sk, "x": None, "z": None,
                                "title": f"{'Our' if sk == 'us' else opp + chr(39) + 's'} first tech {tl} lab", "text": hum(name)})
    moments.sort(key=lambda m: m["t"])
    return {"head": {"text": text, "who": who, "since": since}, "lead": lead, "moments": moments,
            "problems": problems(D, dead, F, opp)}


def problems(D, dead, F, opp):
    """What cost us the most metal, the largest first: {what, metal, why, t, them, them_why}. Each is a count of metal lost,
    thrown away or never earned, so they can be ranked; they overlap (a tower lost in a fight is in both) and are not to be
    summed. `them` is the same count for the enemy (owner, 2026-12-26: "ALSO SHOW THIS COMPARED TO ENEMY TEAM"), None where
    theirs isn't known."""
    P, sd, out = D["pts"], D["sides"], []
    end = P[-1]["t"]
    for f in F:
        net = f["us"] - f["them"]
        if net > 0:
            out.append({"what": f"A lost fight {f['area']}".strip() + f" at {mmss(f['t0'])}", "t": f["t0"],
                        "why": f"{f['us']:,} metal lost for {f['them']:,} killed" + (f": {f['lost_us']}" if f["lost_us"] else ""),
                        "metal": f["us"], "them": f["them"], "them_why": f["lost_them"]})

    def deadliest(sk):
        last = {}
        for t, team, code, name, _hp, metal in D.get("dmg") or []:
            if D["of"].get(team) == sk and t <= end:
                e = last.setdefault(name, {})
                if metal > 0 and "t" not in e:
                    e["t"] = t
                e[team] = metal
        if not last:
            return None
        name, e = max(last.items(), key=lambda x: sum(v for k, v in x[1].items() if k != "t"))
        m = round(sum(v for k, v in e.items() if k != "t"))
        return (name, m, e.get("t", 0)) if m > 0 and name not in ("-", "?") else None
    worst, best = deadliest("them"), deadliest("us")
    if worst:
        name, m, t = worst
        out.append({"what": f"{name} did the most damage to us", "metal": m, "t": t,
                    "why": f"{m:,} metal of damage, first at {mmss(t)}", "them": best[1] if best else None,
                    "them_why": f"our {best[0]} did the most to them" if best else ""})
    W = (D.get("winners") or {}).get("players") or []
    short = mins = 0
    first = None
    for i, p in enumerate(P[1:], 1):
        there = []
        for w in W:
            r = [x for x in w["rows"] if x[0] <= p["t"]]
            if r and w["seconds"] >= p["t"]:
                there.append(r[-1][1])
        if there and p["us"].get("minc", 0) < min(there):
            dt = p["t"] - P[i - 1]["t"]
            short += (min(there) - p["us"]["minc"]) * dt
            mins += dt
            first = p["t"] if first is None else first
    if short:
        out.append({"what": "Metal income under every same-map winner's", "metal": round(short), "t": first,
                    "why": f"for {mmss(mins)} of the game, first at {mmss(first)}, against {D['winners']['which']}", "them": None, "them_why": ""})
    ex = P[-1]["us"].get("m_excess") or 0
    if ex >= 1:
        t = next((p["t"] for p in P if (p["us"].get("m_excess") or 0) >= 1), end)
        out.append({"what": "Metal thrown away with full stores", "metal": round(ex), "t": t, "why": f"first at {mmss(t)}",
                    "them": round(P[-1]["them"].get("m_excess") or 0), "them_why": ""})
    lost = {}
    for d in dead:
        if d[0] <= end:
            lost.setdefault(loss_group(d[2]), {}).setdefault(d[1], []).append(d)
    named = {"commander": "Commander", "building": "other building", "other unit": "unarmed unit"}
    for g, by in lost.items():
        ds, foes, what = by.get("us", []), by.get("them", []), named.get(g, g)
        if ds:
            out.append({"what": f"{len(ds)} {what}{'s' if len(ds) > 1 else ''} lost", "metal": sum(d[6] for d in ds), "t": ds[0][0],
                        "why": f"first at {mmss(ds[0][0])}", "them": sum(d[6] for d in foes),
                        "them_why": f"{len(foes)} of theirs" + (f", first at {mmss(foes[0][0])}" if foes else "")})
    out.sort(key=lambda p: -p["metal"])
    return out


_MV = {}


def movetypes():
    """Each unit def's move type (hover3, tank3, bot2...), from runs/replays_deep.db movedefs; read once."""
    if not _MV:
        _MV.update({n: d["move"] for n, d in deffacts().items()})
    return _MV


EACH_TEAMS = ("dup_labs", "labs", "energy_before_lab", "mex_first_min", "mex_count")   # a player's own opening


def issue_measures(run, text, rows, result, sd, built=None):
    """What the run shown says on each ask of the issues opened by hand (docs/issues_manual.json; owner, 2026-12-08:
    "transfer a visualisation of them to the web interface? you are ignoring everything otherwise or regressing"): per
    measure key, {"v": what this game did, "ok": True/False/None (None: no verdict from one game)}. Our side only (its
    `[ANV] built` lines); the same-map winners where the database has the same fact. In a team game the opening and the
    labs are told team by team (`EACH_TEAMS`: four teams' first labs read as "the same twice"), the rest for our teams
    together, and no 1v1 winner stands beside either (v1a165, 2026-12-26). `built`: one team's own, for that."""
    T, MV, names, ud = techdefs(), movetypes(), unit_names(run), deffacts()
    mates = {}
    if built is None:
        told = as_log(text).all(r"\[ANV\] built (\S+) t=(\d+)s(?: @t(\d+))?", "ANV")
        built = [(int(t), u) for u, t, _ in told]
        for u, t, who in told:
            mates.setdefault(who, []).append((int(t), u))
    mm = lambda s: f"{s // 60}:{s % 60:02d}"  # noqa: E731
    first = lambda f: next(((t, u) for t, u in built if f(u)), None)  # noqa: E731
    count = lambda f: sum(1 for _, u in built if f(u))  # noqa: E731
    is_lab = lambda u: T.get(u, (1, False, False))[1]  # noqa: E731
    is_mex = lambda u: "mex" in u or "moho" in u  # noqa: E731
    # the defs' own facts where the deep capture has them: radar reach, a scout (fast, cheap, unarmed or near so)...
    d = lambda u: ud.get(u, {})  # noqa: E731
    out = {}
    # extractor upgrades: tech 2 extractors built
    t2m = [(t, u) for t, u in built if is_mex(u) and T.get(u, (1,))[0] >= 2]
    out["t2_mex"] = {"v": f"{len(t2m)} built" + (f", first at {mm(t2m[0][0])}" if t2m else " (none all game)"),
                     "ok": bool(t2m)}
    tl = [x for x in tiers(run, sd).get("us", []) if x[1] == "lab"]
    out["t2_lab"] = {"v": (f"T2 lab at {mm(tl[0][2])}" if tl else "no T2 lab") +
                     (f"; T3 lab at {mm(tl[1][2])}" if len(tl) > 1 else ""), "ok": None if tl else False}
    # hovercraft where the map has no water: the platform (its in-game name) or a unit moving as a hover
    # a hover move type is `hover`/`hhover`; the Platypus's `ahover2` is the amphibious bots' and was counted as one (v1a18)
    hov = [u for _, u in built if re.match(r"h*hover", MV.get(u) or "") or "Hovercraft" in names.get(u, "")]
    dry = not has_water(run)
    out["hover_dry"] = {"v": (f"{len(hov)} hovercraft builds" if hov else "none") + (" on a map without water" if dry else " (the map has water)"),
                        "ok": (not hov) if dry else None}
    labs = [u for _, u in built if is_lab(u)]
    same = sorted({u for u in labs if labs.count(u) > 1})
    out["dup_labs"] = {"v": f"{len(labs)} labs" + (f", the same twice: {', '.join(names.get(u, u) for u in same)}" if same else ", none twice"),
                       "ok": not same}
    out["labs"] = {"v": ", ".join(f"{names.get(u, u)} at {mm(t)}" for t, u in built if is_lab(u)) or "no lab", "ok": None}
    out["result"] = {"v": result or "not over", "ok": (result or "").startswith("WIN") if result else None}
    lab0 = first(is_lab)
    pre = [u for t, u in built if lab0 and t <= lab0[0] and not is_lab(u)]
    en = [u for u in pre if any(k in u for k in ("solar", "wind", "win", "tide")) and not is_mex(u)]
    out["energy_before_lab"] = {"v": f"{len(en)} energy, {sum(map(is_mex, pre))} extractors before the lab" +
                                (f" ({mm(lab0[0])})" if lab0 else " (no lab)"), "ok": None}
    m1 = sum(1 for t, u in built if is_mex(u) and t <= 60)
    out["mex_first_min"] = {"v": f"{m1} extractors in the first minute", "ok": None}
    mexn = {k: sum(1 for t, u in built if is_mex(u) and t <= k * 60) for k in (4, 8)}
    out["mex_count"] = {"v": f"{mexn[4]} extractors by 4:00, {mexn[8]} by 8:00 (built, losses not taken off)", "ok": None}
    # constructor turrets against one per +5 metal income (#125's practical ratio, shown as his yardstick)
    peak = max((r["us"].get("minc") or 0 for r in rows if isinstance(r.get("us"), dict)), default=0)
    nano = count(lambda u: d(u).get("static") and d(u).get("builder") and not d(u).get("fac"))
    out["nano_per_inc"] = {"v": f"{nano} constructor turrets; peak metal income {peak:.1f} (one per +5: {peak / 5:.0f})",
                           "ok": nano >= int(peak / 5) if peak else None}
    tw = [u for _, u in built if d(u).get("static") and d(u).get("armed") and not d(u).get("air")]
    out["towers"] = {"v": f"{len(tw)} towers" + (f", first at {mm(first(lambda u: u in tw)[0])}" if tw else ""), "ok": None}
    rad = first(lambda u: d(u).get("static") and d(u).get("radar", 0) > 0 and not d(u).get("fac"))
    out["radar_first"] = {"v": f"first radar at {mm(rad[0])}" if rad else "no radar", "ok": None}
    # a scout: mobile, sees at least three times as far as it shoots and at least as far as a Flea (600): Fleas, Rovers,
    # Blinks, radar vehicles, AWACS; not a Pawn (sight 429, range 180), a transport or a jammer
    sc = [(t, u) for t, u in built if d(u) and not d(u).get("static") and not d(u).get("builder")
          and d(u)["sight"] >= max(3 * d(u)["range"], 600)]
    air = [(t, u) for t, u in sc if d(u).get("air")]
    out["scouts"] = {"v": (f"{len(sc)} scouts, first {names.get(sc[0][1], sc[0][1])} at {mm(sc[0][0])}" if sc else "no scout") +
                     f"; {len(air)} by air", "ok": bool(sc)}
    juno = count(lambda u: "juno" in u)
    seis = count(lambda u: "seismic" in names.get(u, "").lower())
    aa = count(lambda u: bool(d(u).get("static") and d(u).get("armed")) and ("AA" in names.get(u, "") or "Anti-Air" in names.get(u, "")))
    out["counter_intel"] = {"v": f"Junos {juno}, seismic detectors {seis}, AA buildings {aa}", "ok": None}
    last = rows[-1]["us"] if rows and isinstance(rows[-1].get("us"), dict) else {}
    cs = [r["us"].get("cov_sight") for r in rows if isinstance(r.get("us"), dict) and r["us"].get("cov_sight") is not None]
    out["cov_sight"] = {"v": (f"sight covers {sum(cs) / len(cs):.1f}% of the map on average, {last.get('cov_sight', 0):.1f}% at the end"
                              if cs else "sight coverage not recorded"), "ok": None}
    # against the same-map winners where they built the same thing: each winner's first one (or "none in their m:ss
    # game"), and the verdict: ours no later than the latest winner who did, none at all when every winner built one
    ws, which = winner_built(mapname(run)) if len(sd["us"]["teams"]) < 2 else ([], "")
    is_t2mex = lambda u: is_mex(u) and T.get(u, (1,))[0] >= 2  # noqa: E731
    is_radar = lambda u: bool(d(u).get("static") and d(u).get("radar", 0) > 0 and not d(u).get("fac"))  # noqa: E731
    is_scout = lambda u: bool(d(u) and not d(u).get("static") and not d(u).get("builder")  # noqa: E731
                              and d(u)["sight"] >= max(3 * d(u)["range"], 600))
    is_t2lab = lambda u: is_lab(u) and T.get(u, (1,))[0] >= 2  # noqa: E731
    for k, f in (("t2_mex", is_t2mex), ("radar_first", is_radar), ("scouts", is_scout), ("t2_lab", is_t2lab)):
        if not ws or k not in out:
            continue
        theirs = [next((t for t, u in b if f(u)), None) for _, _, b in ws]
        txt = ", ".join(mm(t) if t is not None else f"none in {mm(g)}" for t, (_, g, _) in zip(theirs, ws))
        out[k]["v"] += f"; {which}: {txt}"
        did = [t for t in theirs if t is not None]
        ours = next((t for t, u in built if f(u)), None)
        if did:
            out[k]["ok"] = ours is not None and ours <= max(did)
    if len(mates) > 1:
        each = {who: issue_measures(run, text, rows, result, sd, mates[who]) for who in sorted(mates)}
        for k, m in out.items():
            if k in EACH_TEAMS:
                oks = [e[k]["ok"] for e in each.values()]
                out[k] = {"v": " | ".join(f"team {who}: {e[k]['v']}" for who, e in each.items()),
                          "ok": None if None in oks else all(oks)}
            elif k != "result":
                m["v"] += f" (our {len(mates)} teams together)"
    return out


def issue_view(run, text, rows, result, sd):
    """The issues opened by hand (docs/issues_manual.json), each ask with its measure on this run filled in: the
    status is the measure's verdict where one game gives one, else the ask's own status."""
    p = os.path.join(ROOT, "docs", "issues_manual.json")
    if not os.path.exists(p):
        return []
    with open(p, encoding="utf-8") as fh:
        doc = json.load(fh)
    try:
        M = issue_measures(run, text, rows, result, sd)
    except Exception as e:  # a measure that fails says so on the page, the rest still shows
        M = {"_error": {"v": f"measures failed: {e}", "ok": None}}
    out = []
    for i in doc.get("issues", []):
        asks = []
        for a in i.get("asks", []):
            m = M.get(a.get("measure") or "")
            st = a.get("status")
            if m and m["ok"] is not None:
                st = "met" if m["ok"] else "missed"
            asks.append({"ask": a["ask"], "status": st or "measured", "note": a.get("note", ""), "measure": a.get("measure"),
                         "v": m["v"] if m else None})
        out.append({k: i[k] for k in ("n", "by", "on", "title")} | {"asks": asks})
    return out


_DF = {}


def deffacts():
    """Each unit def's facts the views read, from runs/replays_deep.db (unitdefs, movedefs); read once."""
    if not _DF:
        db, got = deepdb(), {}
        if db:
            mv = dict(db.execute("SELECT unit, movedef FROM movedefs").fetchall())
            for n, tl, fac, st, b, a, air, radar, sight, rng, cost, speed in db.execute(
                    "SELECT name, tl, factory, static, builder, armed, air, radar, sight, range, cost_m, speed FROM unitdefs"):
                got[n] = dict(tl=int(tl or 1), fac=bool(fac), static=bool(st), builder=bool(b), armed=bool(a), air=bool(air),
                              radar=radar or 0, sight=sight or 0, range=rng or 0, cost=cost or 0, speed=speed or 0,
                              move=mv.get(n) or "")
            db.close()
        got.setdefault("", dict(tl=1, fac=False, static=False, builder=False, armed=False, air=False, radar=0, sight=0,
                                range=0, cost=0, speed=0, move=""))
        _DF.update(got)   # all at once: another thread asking meanwhile never sees half of them
    return _DF


def loss_group(n):
    """Which row of *Largest problems* a lost unit counts in. The unit list marks labs and plants as factories and not as
    static, so both are asked: v1a187 told 26 constructors lost for 10,715 metal, two of them our vehicle plants (3,170)."""
    f = deffacts().get(n, deffacts()[""])
    return "commander" if re.match(r"(arm|cor|leg)com", n) else "extractor" if _is_mex(n) else \
        "building" if f["static"] or f["fac"] else "constructor" if f["builder"] else "fighter" if f["armed"] else "other unit"


def _is_mex(n):
    return "mex" in n or "moho" in n


# What the issues opened by hand talk about, as a measure of the units a side has standing at a moment (finished, alive):
# (key, issues, title, what it shows, unit, f(defs standing, facts, map spots) -> value or None). Owner, 2026-12-08:
# "visualise what the manually opened tickets TALK ABOUT" / "UPGRADED MEX % FOR EXAMPLE". Shown for us, the opponent
# and each same-map 1v1 winner (CLAUDE.md: the yardstick is the players, BARb only the opponent).
def _share(num, den):
    return round(100 * num / den, 1) if den else None


TOPICS = (
    ("mex_up", "#145", "Extractors upgraded", "share of standing metal extractors that are tech 2 (a moho makes about 4x)", "%",
     lambda u, F, s: _share(sum(1 for n in u if _is_mex(n) and F.get(n, F[""])["tl"] >= 2), sum(1 for n in u if _is_mex(n)))),
    ("mex_held", "#125 #145", "Metal spots held", "standing extractors as a share of the map's metal spots", "%",
     lambda u, F, s: _share(sum(1 for n in u if _is_mex(n)), s) if s else sum(1 for n in u if _is_mex(n))),
    ("army_t2", "#145", "Army at tech 2+", "share of the standing army's metal (armed, mobile, not builders) in tech 2 or 3 units", "%",
     lambda u, F, s: _share(sum(F[n]["cost"] for n in u if n in F and F[n]["armed"] and not F[n]["static"] and not F[n]["builder"] and F[n]["tl"] >= 2),
                            sum(F[n]["cost"] for n in u if n in F and F[n]["armed"] and not F[n]["static"] and not F[n]["builder"]))),
    ("nano", "#125", "Constructor turrets", "standing constructor turrets (#125 asks for about one per +5 metal income)", "",
     lambda u, F, s: sum(1 for n in u if n in F and F[n]["static"] and F[n]["builder"] and not F[n]["fac"])),
    ("towers", "#125", "Defences", "standing armed buildings (light laser turrets against leaks, anti-air...)", "",
     lambda u, F, s: sum(1 for n in u if n in F and F[n]["static"] and F[n]["armed"])),
    ("scouts", "#48", "Scouts", "standing units that see at least three times as far as they shoot and 600 or more (Flea, Rover, Blink, radar vehicles, AWACS)", "",
     lambda u, F, s: sum(1 for n in u if n in F and not F[n]["static"] and not F[n]["builder"] and F[n]["sight"] >= max(3 * F[n]["range"], 600))),
    ("radars", "#48", "Radars", "standing radar buildings: the early warning", "",
     lambda u, F, s: sum(1 for n in u if n in F and F[n]["static"] and F[n]["radar"] > 0 and not F[n]["fac"])),
    ("cintel", "#48", "Counter-intelligence", "standing Junos and seismic detectors", "",
     lambda u, F, s: sum(1 for n in u if "juno" in n or n in ("armsd", "corsd", "legsd"))),
    ("hover", "#145", "Hovercraft", "standing hovercraft and hovercraft platforms", "",
     lambda u, F, s: sum(1 for n in u if n in F and (re.match(r"h*hover", F[n]["move"] or "") or n in ("armhp", "corhp", "leghp", "armfhp", "corfhp")))),
)
_TPW = Kept(12)


def winner_topics(mapn):
    """The topic series of each same-map 1v1 winner whose game is in the deep capture (d_unit: each unit's finish and
    death), every 10 game seconds, with the map's metal spots (d_spot) and the share of the map in its sight (d_vision);
    read once per map and set of winners."""
    ws = same_map(mapn)
    if (mapn, ws) in _TPW:
        return _TPW[mapn, ws]
    F = deffacts()
    out, spots, db = [], 0, deepdb() if any(w[4] for w in ws) else None
    for rid, team, name, mins, deep in ws:
        if not deep:
            continue
        us = db.execute("SELECT def, done_f, died_f FROM d_unit WHERE replay_id = ? AND team = ? AND done_f IS NOT NULL",
                        (rid, team)).fetchall()
        if not us:
            continue
        sp = db.execute("SELECT COUNT(*) FROM d_spot WHERE replay_id = ?", (rid,)).fetchone()[0]
        spots = spots or sp
        # to the game's end, not past it: at the close every unit is marked dead
        end = int((mins or 0) * 1800) or max(f for _, f, _ in us)
        # and before the loser's units are all removed when they give up (one sample, 10 s, earlier)
        lost = db.execute("SELECT MAX(died_f) FROM d_unit WHERE replay_id = ? AND team != ?", (rid, team)).fetchone()[0]
        if lost:
            end = min(end, lost - 300)
        ser = {k: [] for k, *_ in TOPICS}
        for f in range(0, end, 300):
            alive = [n for n, a, d in us if a <= f and (d is None or d > f)]
            for k, _, _, _, _, fn in TOPICS:
                v = fn(alive, F, sp)
                if v is not None:
                    ser[k].append([f // 30, v])
        # the share of the map its team saw: d_vision's grid, one character per cell, non-zero where in sight
        vis = db.execute("SELECT f, ally, grid FROM d_vision WHERE replay_id = ? ORDER BY f", (rid,)).fetchall()
        if vis:
            allies = sorted({al for _, al, _ in vis})
            ally = allies[team] if team < len(allies) else allies[0]
            ser["sight"] = [[f // 30, _share(sum(1 for c in g if c not in "0 "), len(g.strip()))] for f, al, g in vis if al == ally and f < end]
        out.append([name, end // 30, ser])
    if db:
        db.close()
    # the text says when only some of them could be drawn (until 2026-12-23 Mariposa Island drew one of three as all three)
    which = same_map_text(mapn)
    if ws and len(out) < len(ws):
        which += ", none of them in the deep capture" if not out else f", {len(out)} of them in the deep capture"
    _TPW[mapn, ws] = (out, spots, which)
    return _TPW[mapn, ws]


def topics(run, sd):
    """The topic series for us (every team of our side, `sides`) and the opponent from the run's unit history (every 5 game
    seconds; finished units only), next to the winners'. Until 2026-12-26 only team 0 was us and our allies were counted
    with the enemy (v1a164 26:35, 4v4: "13 vs 76 extractors" on the page, 37 against 49 on the map)."""
    H, F = history(run), deffacts()
    W, spots, which = winner_topics(mapname(run))
    if len(sd["us"]["teams"]) > 1:   # one player's extractors are no measure of four teams' (as in `winners`)
        W, which = [], TEAMGAME % len(sd["us"]["teams"])
    kinds, ours = H["kinds"], tuple(sd["us"]["teams"])

    def look(i):
        side = {"us": [], "them": []}
        for k, _x, _z, _hp, b in H["snaps"][i]:
            if b >= 100:
                side["us" if kinds[k][0] in ours else "them"].append(kinds[k][1])
        return {s: [fn(alive, F, spots) for *_, fn in TOPICS] for s, alive in side.items()}
    ser = {"us": {k: [] for k, *_ in TOPICS}, "them": {k: [] for k, *_ in TOPICS}}
    for f, v in per_snap(run, ("topics", spots, ours), H, look).items():
        for s, vals in v.items():
            for (k, *_), x in zip(TOPICS, vals):
                if x is not None:
                    ser[s][k].append([f // 30, x])
    # the spots are known from a winner's deep capture; without one the extractors are counted, and called that (v1a84 on
    # AcidicQuarry showed 17 extractors as "17%" of the spots)
    held = ["mex_held", "#125 #145", "Extractors", "standing extractors; the map's metal spots are not in our replay library", ""]
    return {"defs": [held if k == "mex_held" and not spots else [k, iss, t, sub, unit] for k, iss, t, sub, unit, _ in TOPICS] +
            [["sight", "#48", "Map in sight", "share of the map inside our sight (the harness's coverage; the winners' from their team's vision grid)", "%"]],
            "us": ser["us"], "them": ser["them"], "winners": W, "which": which, "spots": spots, "src": H["src"]}


def judged_by(run, text, sd, end=None):
    """The indicators we judge a game by (tools/indicators.py, where each says how it is counted), for the page's
    *Indicators* and `/api/view/ind`. The dead are the recorder's own rows; an older game without them has none. Nothing
    after `end` (seconds) counts: the blast that follows the last Commander is no fight."""
    H, F = history(run), deffacts()
    lib = os.path.join(RUNS, "replays.db")
    side = {t: k for k, v in sd.items() for t in v["teams"]}
    dead = [(f / 30, side[t], d, F.get(d, F[""])["cost"]) for f, t, d, _x, _z, built, kt, kind in track_deaths(run) or ()
            if built >= 100 and t in side and (side.get(kt, side[t]) != side[t] or kt is None and kind[0] == "~")]
    return indicators.indicators(
        dict(H, frames=[f for f in H["frames"] if end is None or f <= end * 30]), lambda fn, want: per_snap(run, ("ind", tuple(sd["us"]["teams"])), H, fn, want), sd, dead, F,
        indicators.levels(lib, techdefs()), lib, mapname(run),
        text.all(r"\[ANV-PRIO\] f=(\d+)[^\n|]*\| ([^\n]*)", "ANV-PRIO"),
        text.all(r"\[ANV-FAC\] f=(\d+) [^\n]*? pM=([\d.]+) useM=([\d.]+)", "ANV-FAC"),
        [f for f, in text.all(r"\[ANV-EHOLD\] f=(\d+)()"[:-2], "ANV-EHOLD")])


_CMD = {}   # command topic -> its name
# the engine's AI event topics (Recoil's AISEvents.h, core-rs/src/ffi/events.rs)
EV_NAMES = {1: "init", 2: "release", 3: "update", 4: "message", 5: "created", 6: "finished", 7: "idle", 8: "move failed",
            9: "damaged", 10: "destroyed", 11: "given", 12: "captured", 13: "enemy in sight", 14: "enemy out of sight",
            15: "enemy on radar", 16: "enemy off radar", 17: "enemy damaged", 18: "enemy destroyed", 19: "weapon fired",
            20: "player command", 21: "seismic ping", 22: "order done", 23: "load", 24: "save", 25: "enemy created",
            26: "enemy finished", 27: "lua message"}


def cmd_names():
    """The engine's command topics by number, read once from the bindings (core-rs/src/ffi): `T cmd <topic> ...` lines."""
    if not _CMD:
        got = {0: "none"}
        try:
            with open(os.path.join(ROOT, 'core-rs/src/ffi/commands.rs'), encoding="utf-8") as fh:
                for m in re.finditer(r"pub const COMMAND_(\w+): c_int = (\d+);", fh.read()):
                    got.setdefault(int(m.group(2)), m.group(1).replace("UNIT_", "").replace("_", " ").lower())
        except OSError:
            pass
        _CMD.update(got)
    return _CMD


def tape(run, bin_s=10):
    """The decision tape (runs/<run>/g00/tape_0.txt, core-rs/src/tape.rs) per `bin_s` game seconds: the engine's calls by
    callback group and the time it spent answering them (`T`), the answers that changed (`K`), the questions asked for
    the first time (`D`), and the events by kind (`E`). Read on from where it was read to, never again from its start
    (48 MB for v1a83).

    {bin, groups, events, rows: [[t, calls, ms, changed, new, {group: calls}, {event: n}]], top: [[callback, calls, ms]],
     updates, size}"""
    path = os.path.join(RUNS, *run.split("/"), "g00", "tape_0.txt")
    if not os.path.exists(path):
        return None
    begin = lambda: {"rows": {}, "top": {}, "f": -1, "updates": 0, "died": []}  # noqa: E731
    r_ = game(run).tail(path, begin)
    for text, new in r_[0].parts():
        if new:
            r_[1] = begin()
        _tape(r_[1], text, bin_s)
    s, size = r_[1], r_[0].pos
    R = [[*r[:2], round(r[2], 2), *r[3:5], dict(r[5]), dict(r[6])] for _, r in sorted(s["rows"].items())]
    gsum, esum = {}, {}
    for r in R:
        for k, v in r[5].items():
            gsum[k] = gsum.get(k, 0) + v
        for k, v in r[6].items():
            esum[k] = esum.get(k, 0) + v
    return {"bin": bin_s, "groups": sorted(gsum, key=lambda k: -gsum[k]), "events": sorted(esum, key=lambda k: -esum[k]),
            "rows": R, "top": sorted(([k, v[0], round(v[1], 1)] for k, v in s["top"].items()), key=lambda r: -r[2])[:25],
            "updates": s["updates"], "size": size, "died": [list(d) for d in s["died"]]}


def _tape(s, text, bin_s):
    """The tape's lines `text` added to its state `s`: they belong to the frame last begun (`F`)."""
    rows, top, f, step = s["rows"], s["top"], s["f"], 30 * bin_s

    def row(fr):
        b = max(0, fr) // step
        r = rows.get(b)
        if r is None:
            r = rows[b] = [b * bin_s, 0, 0.0, 0, 0, {}, {}]
        return r
    for line in text.split("\n"):
        c = line[:1]
        if c == "K":
            row(f)[3] += 1
        elif c == "T":
            parts = line.split()
            if len(parts) < 4:
                continue
            if parts[1] == "cmd":  # a command's name is two words: `T cmd <topic> <calls> <ns>` (tape.rs)
                if len(parts) < 5:
                    continue
                topic = cmd_names().get(int(parts[2]), parts[2])
                grp = "paths" if topic.startswith("path") else "orders"  # a path is a question asked as a command
                name = topic if grp == "paths" else "order " + topic
                calls, ns = int(parts[3]), int(parts[4])
            else:
                name, calls, ns = parts[1], int(parts[2]), int(parts[3])
                grp = name.split("_")[0]
            r = row(f)
            r[1] += calls
            r[2] += ns / 1e6
            r[5][grp] = r[5].get(grp, 0) + calls
            t = top.setdefault(name, [0, 0.0])
            t[0] += calls
            t[1] += ns / 1e6
        elif c == "D":
            row(f)[4] += 1
        elif c == "E":
            parts = line.split()
            if len(parts) > 1:
                ev = EV_NAMES.get(int(parts[1]), parts[1])
                if ev == "destroyed" and len(parts) > 2:  # `E 10 <unit> <attacker>` (tape.rs): one of ours lost
                    s["died"].append([max(0, f) / 30, int(parts[2])])
                if ev != "update":
                    r = row(f)[6]
                    r[ev] = r.get(ev, 0) + 1
        elif c == "F":
            try:
                f = int(line[2:])
            except ValueError:
                continue
            s["updates"] += 1
    s["f"] = f


def stances(run, text, unames=None):
    """What each part of the AI was set to do, over the game (owner, 2026-12-08: "ALSO VISUALISE THE DEFENSE/OFFENSE
    STANCE YOU DO FOR THE ARMY AND EVERYTHING ELSE"), from its own log lines:
    army [t, stance, n, our strength, their strength as reckoned, of it unseen, x, z, their army metal as reckoned
    (`budget=`), of it out of sight (`unknown_m=`), 1 when the decision changed stance or target, 0 when kept] (`[ANV-ARMY]`; strength is sqrt(dps x hp), not metal); raids [t sent, t over, n, of, x, z, target,
    how it ended] (`[ANV-RAIDP]`); hunts [t, def, n] (`[ANV-HUNT]`); com [t, what, detail] (`[ANV-SAFE]` armcom,
    `[ANV-RESCUE]` to, `[ANV-CLOAK]`); flee [t, def] (builders' `[ANV-SAFE]` leave); posts [t, on] (`[ANV-POST]`);
    econ [t, what is short] (`[ANV-DECIDE]`); squads [t, lead, n, x, z, act, to x, to z, target or None, why]
    (`[ANV-STANCE]`, each attack the army sets out on, `brain/army.rs`)."""
    # every unit by its in-game name (owner, 2026-12-08: "use fucking real unit names not \"corak\""): Grunt, not corak
    hn = lambda d: (unames or {}).get(d, d)  # noqa: E731
    L = as_log(text)
    num = lambda s, k: float(m.group(1)) if (m := re.search(rf"\b{k}=(-?[\d.]+)", s)) else None  # noqa: E731
    army = []
    for f, what, kept_, x, z, n, r in L.all(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)? \((-?\d+),(-?\d+)\) n=(\d+)([^\n]*)", "ANV-ARMY"):
        army.append([int(f) // 30, what, int(n), num(r, "ours"), num(r, "enemy"), num(r, "unseen"),
                     int(x), int(z), num(r, "budget"), num(r, "unknown_m"), 0 if kept_ else 1])
    raids, open_ = [], None
    for f, what, r in L.all(r"\[ANV-RAIDP\] f=(\d+) (sent|end|killed)([^\n]*)", "ANV-RAIDP"):
        t = int(f) // 30
        if what == "sent":
            s = re.search(r"n=(\d+) of (\d+) to \((-?\d+),(-?\d+)\) v=\S+ (\S+)", r)
            if s:
                if open_:
                    raids.append(open_ + [t, "sent again"])
                open_ = [t, int(s.group(1)), int(s.group(2)), int(s.group(3)), int(s.group(4)), hn(s.group(5))]
        elif open_:
            why = r.split(": ", 1)[1].strip() if ": " in r else what
            raids.append(open_ + [t, why])
            open_ = None
    if open_:
        raids.append(open_ + [None, "still out"])
    raids = [[r[0], r[6], r[1], r[2], r[3], r[4], r[5], r[7]] for r in raids]
    hunts = [[int(f) // 30, hn(d), int(n)] for f, d, n in L.all(r"\[ANV-HUNT\] f=(\d+) (\S+) #\d+ at \([^)]*\) n=(\d+)", "ANV-HUNT")]
    com = []
    # the commander of any faction: only `armcom` was looked for, and a Cortex or Legion game showed no commander at all
    for f, what, over, r in L.all(r"\[ANV-SAFE\] f=(\d+) (?:arm|cor|leg)com #\d+ (leave|hold|fight)( over)?([^\n]*)", "ANV-SAFE"):
        if not over:
            com.append([int(f) // 30, what, f"hp {num(r, 'hp') or 0:.0f}, taking {num(r, 'dps_in') or 0:.0f}/s"])
    for f, x, z, what in L.all(r"\[ANV-RESCUE\] f=(\d+) (?:arm|cor|leg)com #\d+ at \([^)]*\) to \((-?\d+),(-?\d+)\)[^\[\n]*\[save=(\S+)", "ANV-RESCUE"):
        com.append([int(f) // 30, "rescue", f"to save {hn(what.split('@')[0])}"])
    # the `off` line carries no name: the commander's id is read from its `on` lines
    com_ids = {u for u, in L.all(r"\[ANV-CLOAK\] f=\d+ (?:arm|cor|leg)com #(\d+) on", "ANV-CLOAK")}
    for f, u, onoff, why in L.all(r"\[ANV-CLOAK\] f=(\d+) (?:\S+ )?#(\d+) (on|off)([^\n]*)", "ANV-CLOAK"):
        if u in com_ids:
            com.append([int(f) // 30, "cloak " + onoff, (re.search(r"near=\S+", why) or [""])[0] if onoff == "off" else ""])
    com.sort(key=lambda c: c[0])
    flee = [[int(f) // 30, hn(d)] for f, d in L.all(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ leave", "ANV-SAFE") if d != "armcom" and "com" not in d]
    # builders kept at their job under fire: the walk out would not get them clear (`t_go` past `t_die`) or would cost more
    # work than they are worth (owner, 2026-12-08: "a walking builder is a dead investment")
    stay = [[int(f) // 30, hn(d), int(u)] for f, d, u in L.all(r"\[ANV-SAFE\] f=(\d+) (\S+) #(\d+) stay at", "ANV-SAFE")]
    posts = [[int(f) // 30, on] for f, on in L.all(r"\[ANV-POST\] f=(\d+) #\d+ (?:at|kept)[^\n]*? on=(\w+)", "ANV-POST")]
    econ = []
    for f, what in L.all(r"\[ANV-DECIDE\] f=(\d+) u=\d+ ([a-z ]*?) short", "ANV-DECIDE"):
        t = int(f) // 30
        if not econ or econ[-1][1] != what:  # a change of what is short, not every builder asking
            econ.append([t, what])
    # the decision tree as taken: every decision line as [t, part, branch, leaf] (indices into `names`), so the page draws
    # the circuit part -> branch -> outcome with each link as wide as the times it was taken up to the cursor
    names, ix, tree = [], {}, []

    def edge(f, part, branch, leaf):
        ids = []
        for n in (part, branch, leaf):
            if n not in ix:
                ix[n] = len(names)
                names.append(n)
            ids.append(ix[n])
        tree.append([int(f) // 30] + ids)

    for f, u, role in L.all(r"\[ANV-FAC\] f=(\d+) execute (\S+) (\w+)", "ANV-FAC"):
        edge(f, "Lab", role, hn(u))
    for f, what, kept_ in L.all(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)?", "ANV-ARMY"):
        edge(f, "Army", "kept" if kept_ else "chose again", what)
    for f, what, r in L.all(r"\[ANV-RAIDP\] f=(\d+) (\w+)([^\n]*)", "ANV-RAIDP"):
        why = r.split(": ", 1)[1].strip() if what in ("end", "killed") and ": " in r else ""
        if what == "sent":
            why = "at " + (hn(m.group(1)) if (m := re.search(r" v=\S+ (\S+)", r)) else "?")
        edge(f, "Raid planner", {"none": "no party", "sent": "party sent", "on": "party goes on"}.get(what, "party over"),
             (why or what) if what != "none" else "nothing worth the loss")
    for f, kind in L.all(r"\[ANV-PICK\] f=(\d+)[^|\n]*\| (\w+):", "ANV-PICK"):
        edge(f, "Builders", "picked", kind)
    for f, how, r in L.all(r"\[ANV-PLAN\] f=(\d+) u=\d+ (\w+)([^\n]*)", "ANV-PLAN"):
        why = re.match(r":\s*([a-z' ]+?)(?:\s+(?:since|where|\(|at|weighed|of|is)|[,:(]|$)", r)
        edge(f, "Builders' plan", {"next": "went on", "back": "went on", "weighed": "weighed again",
                                    "replanned": "weighed again", "skips": "weighed again"}.get(how, how),
             (why.group(1).strip() if how == "stale" and why else how))
    for f, what in L.all(r"\[ANV-DECIDE\] f=(\d+) u=\d+ ([a-z ]*?) short", "ANV-DECIDE"):
        edge(f, "Economy", "short of", what)
    for t, what, _ in com:
        edge(t * 30, "Commander", "rescue" if what == "rescue" else "cloak" if what.startswith("cloak") else "safety", what)
    for f, d in L.all(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ leave", "ANV-SAFE"):
        if "com" not in d:
            edge(f, "Builders", "safety", "retreat")
    for f, what in L.all(r"\[ANV-POST\] f=(\d+) #\d+ (\w+)", "ANV-POST"):
        edge(f, "Guard posts", "held" if what in ("at", "kept") else "changed", what)
    for f, in L.all(r"\[ANV-SKIP\] f=(\d+)", "ANV-SKIP"):
        edge(f, "Guard posts", "not taken", "skipped")
    # a hunt sent, never one that ended, stayed on or was left (`end`, `stay` and `left` lines were counted as hunts)
    for f, d in L.all(r"\[ANV-HUNT\] f=(\d+) (\S+) #\d+ at \([^)]*\) n=\d+", "ANV-HUNT"):
        edge(f, "Army", "hunt", "hunt " + hn(d))
    tree.sort(key=lambda e: e[0])
    # the units the guard posts hold against the body, each look: the posts' members (`[ANV-POST] ... kept ... n=` and the
    # new posts' `at ... n= of`) summed per frame, the body the `[ANV-ARMY]` line's `n=` that frame (v1a18 24:30, f=37327:
    # posts took 17 of 49 units in one look, the body 9, the Cortex tier-2 push took the base)
    body = {int(f): int(n) for f, n in L.all(r"\[ANV-ARMY\] f=(\d+) \S+ \([^)]*\) n=(\d+)", "ANV-ARMY")}
    held = {}
    for f, n in L.all(r"\[ANV-POST\] f=(\d+) #\d+ (?:kept|at) \([^)]*\) n=(\d+)", "ANV-POST"):
        held[int(f)] = held.get(int(f), 0) + int(n)
    post_hold = [[f // 30, n, body[f]] for f, n in sorted(held.items()) if f in body]
    squads = [[int(f) // 30, int(u), int(n), int(x), int(z), act, int(tx), int(tz), int(at) if at else None, why.strip()[:160]]
              for f, u, n, x, z, act, tx, tz, at, why in
              L.all(r"\[ANV-STANCE\] f=(\d+) squad=#(\d+) n=(\d+) at=\((-?\d+),(-?\d+)\) (\w+) "
                    r"to=\((-?\d+),(-?\d+)\)(?: #(\d+))?([^\n]*)", "ANV-STANCE")]
    out = {"army": army, "raids": raids, "hunts": hunts, "com": com, "flee": flee, "stay": stay, "posts": posts, "econ": econ,
           "names": names, "tree": tree, "post_hold": post_hold, "squads": squads}
    return out


def _hist():
    return {"src": None, "kinds": [], "kid": {}, "frames": [], "snaps": []}


def _kind(s, team, name, human, fl):
    k = (team, name)
    if k not in s["kid"]:
        s["kid"][k] = len(s["kinds"])
        s["kinds"].append([team, name, hum(name, human), fl])
    return s["kid"][k]


def history(run, since=None):
    """Every unit snapshot of the game, for the page's replay (owner, 2026-12-02: "add a replay option ... to replay all
    values in time"). From the harness's live_units_hist.txt (every 5 game seconds, games after 2026-12-02), read on from
    where it was read to; an older game falls back to its deep capture (`tools/game_view.py capture`, every 5 s of its
    d_pos); neither: no units. Compact: each kind once (`kinds`: team, name, human name, flags as the widget writes
    them), each snapshot's rows as [kind, x, z, hp%, built%]. `since`: only the snapshots from that frame on, for a page
    that holds the earlier ones (a live game's history was sent whole every time: 3.7 MB for v1a83)."""
    if not run:
        return {k: v for k, v in _hist().items() if k != "kid"}
    G = game(run)
    path = os.path.join(G.cfg, "live_units_hist.txt")
    with G.hist:
        r = G.tail(path, _hist)
        if os.path.exists(path):
            for text, new in r[0].parts():
                if new:
                    r[1] = _hist()
                    G.snap.clear()
                s = r[1]
                s["src"] = "harness"
                for ln in text.split("\n"):
                    c = ln.split("\t")
                    if len(c) == 8:
                        if s["snaps"]:
                            s["snaps"][-1].append((_kind(s, int(c[0]), c[1], c[2], int(c[7])), int(c[3]), int(c[4]), int(c[5]), int(c[6])))
                    elif len(c) == 1 and c[0].strip().isdigit():
                        s["frames"].append(int(c[0]))
                        s["snaps"].append([])
        elif not r[1]["src"]:
            r[1] = _deep_history(run)
        s = r[1]
        i = bisect.bisect_left(s["frames"], since) if since is not None else 0
        snaps = s["snaps"][i:]
        if snaps:   # the last one may still be added to
            snaps[-1] = list(snaps[-1])
        return {"src": s["src"], "kinds": s["kinds"][:], "frames": s["frames"][i:], "snaps": snaps}


def _deep_history(run):
    s, db, rid = _hist(), deepdb(), "ours-" + run
    if not db:
        return s
    units = {u: (d, t) for u, d, t in db.execute("SELECT u, def, team FROM d_unit WHERE replay_id=?", (rid,))}
    if units:
        s["src"] = "deep capture"
        names = unit_names(run)
        # the widget's flags from the defs: moves, armed, lab, builder
        fl = {n: (0 if st else 1) + (2 if a else 0) + (4 if fa else 0) + (8 if b else 0)
              for n, st, a, fa, b in db.execute("SELECT name, static, armed, factory, builder FROM unitdefs")}
        # the harness's own spacing (150 frames, 5 game seconds), so both sources replay alike
        for f, u, x, z, h, b in db.execute("SELECT f, u, x, z, hp, build FROM d_pos WHERE replay_id=? AND f % 150 = 0 "
                                           "ORDER BY f", (rid,)):
            if not s["frames"] or f != s["frames"][-1]:
                s["frames"].append(f)
                s["snaps"].append([])
            d, t = units.get(u, ("?", 0))
            s["snaps"][-1].append((_kind(s, t, d, names.get(d, d), fl.get(d, 0)), int(x), int(z), int(100 * (h or 0)),
                                   int(100 * (b if b is not None else 1))))
    db.close()
    return s


def unit_names(run):
    """Unit code -> in-game name, from the run's own list; a game played in memory writes none, and the names are the
    game's, the same in every run's list: then the newest real game's."""
    own = os.path.join(RUNS, *(run or "-").split("/"), "g00", "LuaUI", "Config", "live_names.txt")
    return namelist(own) or all_names()


def kv(s):
    """key=value pairs of a log line; numbers as numbers, a/b as [a, b]."""
    out = {}
    for k, v in re.findall(r"(\w+)=([^\s\[\]]+)", s):
        if k in out:
            continue
        if "/" in v and all(re.fullmatch(r"-?[\d.]+", p) for p in v.split("/")):
            out[k] = [float(p) for p in v.split("/")]
        elif re.fullmatch(r"-?[\d.]+|inf", v):
            out[k] = float(v)
        else:
            out[k] = v
    return out


# `[ANV-EUSE]`'s origins, in its order: the energy use line, then who draws it
EUSE = ("use", "com", "con", "nano", "lab", "raise", "upkeep", "conv", "rest")


# why a builder's plan was thrown away (`[ANV-PLAN] ... stale: <reason>`), in the page's words: what the reason starts with
STALE = (("a lab done", "a lab finished"), ("its next job would run", "energy would run short"), ("energy binds", "energy became short"),
         ("metal binds", "metal became short"), ("a building lost", "a building lost near it"),
         ("a foe made", "an enemy made it a loss"), ("a fighter of theirs", "an enemy fighter on its way"),
         ("their clock", "their lab seen"), ("its next site", "the place can't be built on"), ("economy", "income changed"))
# what a builder's decision came to (`[ANV-DECIDE]`), in the page's words
DECIDED = (("carried out", "a job given"), ("outvalued", "another job worth more"), ("nothing short", "no job worth its cost"),
           ("energy and metal short", "energy and metal short"), ("energy short", "energy short"), ("metal short", "metal short"),
           ("more thrown", "more thrown away than short"), ("no job for it", "no job for it"), ("no decision left", "nothing left to decide"))


def fn_at(text, line):
    """The name of the function that line number `line` of Rust source `text` stands in, None outside every function"""
    for l in reversed(text.splitlines()[:line]):
        m = re.match(r"\s*(?:pub(?:\([a-z]+\))? )?fn (\w+)", l)
        if m:
            return m[1]
    return None


def code_line(run, who, memo={}):
    """An asker logged as a line of our code (`brain/army.rs#8983`: it asked outside every timed part) in words: its
    function, file and line, read from the code that game ran on. Any other asker as it is"""
    m = re.fullmatch(r"([\w/]+\.rs)#(\d+)", who)
    if not m:
        return who
    try:
        with open(os.path.join(ROOT, "runs", run, "code.json"), encoding="utf8") as f:
            commit = json.load(f)["commit"]
    except (OSError, ValueError, KeyError):
        return f"{m[1]} line {m[2]}"
    if (commit, m[1]) not in memo:
        got = subprocess.run(["git", "-C", ROOT, "show", f"{commit}:core-rs/src/{m[1]}"], capture_output=True)
        memo[commit, m[1]] = got.stdout.decode("utf8", "replace")
    fn = fn_at(memo[commit, m[1]], int(m[2]))
    return f"{fn} ({m[1]} line {m[2]})" if fn else f"{m[1]} line {m[2]}"


def asked_by(L):
    """[minute's end frame, the parts with their calls, the names among them that are questions] of every `[ANV-TIME] jobs`
    line. A question is told by the log itself (`question_counts.asked_names`) as well as by the core's own list: a log of
    another version than the checkout's holds kinds the list doesn't know, and the page left them out (owner, 2026-12-24:
    "reflect all the hidden questions on the site" / "leave nothing out")"""
    got = [(int(f), jobs) for f, jobs in L.all(r"\[ANV-TIME\] f=(\d+) jobs ms/calls: ([^\n]*)", "ANV-TIME")]
    names = set().union(*(question_counts.asked_names(jobs) for _, jobs in got)) if got else set()
    out = []
    for f, jobs in got:
        ps = [(k, int(c)) for k, c in re.findall(r"(\S+?)=\d+/(\d+)", jobs)]
        out.append((f, ps, {k for k, _ in ps if k.split("@", 1)[0] in names or is_question(k)}))
    return out


def churn(run, L, g00):
    """The work done over again, by game minute, for the page's charts (owner, 2026-12-23: "Just like questions per
    minute, make sure that every other possible part of the churn is well charted on that site"). Every list is
    [minute, {what: count}] but `slow` ([minute, slowest update in ms, updates over the frame limit]). `one` needs the
    game's orders (a memory game's tape, a real game's deep capture) and is empty without them."""
    out = {}

    def add(key, frame, what, n=1):
        row = out.setdefault(key, {}).setdefault(int(frame) // 1800, {})
        row[what] = row.get(what, 0) + n

    def word(table, said):
        return next((w for p, w in table if said.startswith(p)), "other")

    for f, who in L.all(r"\[ANV-DITHER\] f=(\d+) u=\d+ from=(\w+)", "ANV-DITHER"):
        add("back", f, who)
    for f, what, why in L.all(r"\[ANV-PLAN\] f=(\d+) u=\d+ (stale|weighed again): ([^\n]*)", "ANV-PLAN"):
        add("plans", f, word(STALE, why) if what == "stale" else "what it was weighed on changed")
    seen = set()
    for f, said in L.all(r"\[ANV-DECIDE\] f=(\d+) u=\d+ ([^\n]*)", "ANV-DECIDE"):
        add("decided", f, word(DECIDED, said))
        # the stop gate `redecided`: one building at one place decided again, by any builder
        m = re.match(r"(?:carried out|outvalued): ([a-z0-9_]+@-?\d+,-?\d+)", said)
        if m:
            if m[1] in seen:
                add("wasted", f, "same building decided again")
            seen.add(m[1])
    for f, end in L.all(r"\[ANV-ORDER\] f=(\d+) u=\d+ build \S+ at \(-?\d+,-?\d+\) (idle after|refused|frame killed)", "ANV-ORDER"):
        add("wasted", f, {"idle after": "never begun", "refused": "refused by the game"}.get(end, "shot down unfinished"))
    # a round is written as several lines: each number is counted once
    rounds = set()
    for f, n in L.all(r"\[ANV-COMMAND\] f=(\d+) round=(\d+) ", "ANV-COMMAND"):
        if n not in rounds:
            rounds.add(n)
            add("rounds", f, "rounds")
    for f, mode in L.all(r"\[ANV-STANCE\] f=(\d+) squad=\S+ n=\d+ at=\S+ (\w+)", "ANV-STANCE"):
        add("squads", f, mode)
    # every kind and every asker of the game, none left out: [kind, who ("" for the kind itself), all, worst minute's, that
    # minute, minutes at the limit]; the distance checks a minute (`dist`), which only a version that counts them logs:
    # without them the page says "not counted", never 0
    asked, dist = {}, []
    for f, ps, names in asked_by(L):
        # the line is written at the minute's end. `<kind>@<who>` splits `<kind>`, so each chart reads one of the two
        for k, c in ps:
            kind, _, who = k.removeprefix("ask.").partition("@")
            if k == "distance":
                dist.append([(f - 1) // 1800, c])
            elif c and k in names:
                who = code_line(run, who)
                a = asked.setdefault((kind, who if "@" in k else ""), [0, 0, 0, 0])
                a[0] += c
                a[3] += c >= PART_MAX
                if c > a[1]:
                    a[1:3] = [c, (f - 1) // 1800]
                if "@" not in k:
                    add("kinds", f - 1, kind, c)
                else:
                    add("askers", f - 1, kind + " @ " + who, c)
            elif c:
                add("parts", f - 1, k, c)
        add("over", f - 1, "questions", sum(c >= PART_MAX for k, c in ps if k in names))
        add("over", f - 1, "other work", sum(c >= PART_MAX for k, c in ps if k not in names))
    import stop_gates
    recent, top = {}, {}
    for f, u, what in stop_gates.orders_of(g00)[0] or ():
        if " ^fight" not in what:  # as the churn gate counts: the fighting micro has no limit (owner, 2026-12-20)
            q = recent.setdefault(u, [])
            q.append(f)
            while f - q[0] >= stop_gates.CHURN_FRAMES:
                q.pop(0)
            top[f // 1800] = max(top.get(f // 1800, 0), len(q))
    rows = {k: [] for k in ("back", "plans", "decided", "wasted", "rounds", "squads", "kinds", "askers", "parts", "over")}
    for k, by in out.items():
        # a chart shows a handful of names: the game's largest are kept, the rest are one
        total = {}
        for c in by.values():
            for what, n in c.items():
                total[what] = total.get(what, 0) + n
        keep = set(sorted(total, key=lambda w: -total[w])[:7 if len(total) > 8 else 8])
        for t in sorted(by):
            c = {}
            for what, n in by[t].items():
                what = what if what in keep else "other"
                c[what] = c.get(what, 0) + n
            rows[k].append([t, c])
    rows["asked"] = sorted(([k, w, *a] for (k, w), a in asked.items()), key=lambda r: -r[2])
    rows["dist"] = dist
    rows["one"] = [[t, {"orders": n}] for t, n in sorted(top.items())]
    rows["slow"] = [[(int(f) - 1) // 1800, int(w), int(o)] for f, w, o in
                    L.all(r"\[ANV-TIME\] f=(\d+) ms per minute: [^\n]*? worst=(\d+) over=(\d+)", "ANV-TIME")]
    return rows


def owns(run, text, teams, names):
    """{team: its `decided` rows and its `stances`} for each of our teams, from the lines it signed. The decision tree
    stays the side's, told once: it is by far the largest part (v1a165: 438,275 rows)."""
    out = {}
    for n in sorted(int(t) for t, v in teams.items() if (v.get("ai") or "").lower().startswith("anarv")):
        L = Own(as_log(text), n)
        st = stances(run, L, names)
        out[str(n)] = dict(decided(L), stances={k: v for k, v in st.items() if k not in ("tree", "names")})
    return out


def build_why(looks, f, job):
    """Why a builder was given `job` (kind@x,z) at frame `f`, from its own last weighing (`looks`: [frame, the `[ANV-PICK]` line's rest]) of
    the 3 s before: what the place brings, what it risks, and what it was chosen over. None of it where that weighing isn't logged"""
    text = next((x for at, x in reversed(looks) if 0 <= f - at <= 90 and job in x), None)
    if text is None:
        return ["its comparison isn't in the log"]
    opts = re.findall(r"\| ?\w+:(\w+)@(-?\d+),(-?\d+) v=(-?\d+) t=(\d+)([^|]*)", "| " + text.split(" | ", 1)[-1])
    own = next((o for o in opts if f"{o[0]}@{o[1]},{o[2]}" == job), None)
    out = []
    if own:
        note = lambda k: (re.search(r"\b" + k + r"=(-?[\d.]+)", own[5]) or [None, None])[1]
        if note("up") in ("1", "2"):
            out.append("replaces a simple extractor")
        if note("gm"):
            out.append(f"brings {float(note('gm')):.1f} metal a second")
        if note("held"):
            out.append(f"{100 * float(note('held')):.0f} % sure to keep it against raids")
        risk = re.search(r"way_unseen=\d+ share=([\d.]+)", own[5])
        if risk:
            out.append(f"{100 * float(risk[1]):.0f} % risk that the builder dies on the way")
        if note("com_risk"):
            out.append(f"risk for the Commander counted as {int(float(note('com_risk'))):,}")
    others = [f"{hum(o[0])} ({int(o[3]):,} in {o[4]} s)" for o in opts if f"{o[0]}@{o[1]},{o[2]}" != job][:3]
    return out + ["most worth for its time; chosen over " + ", ".join(others) if others else "nothing else was worth weighing"]


def role_why(what, k):
    """Why a player's role changed (`[ANV-ROLE]`), in plain words: what our side holds against their army as it was reckoned. Games before
    version `ql` logged no reckoning: nothing is said of them"""
    if "margin" not in k or not float(k.get("theirs", 0)):
        return []
    margin, theirs, can = (round(float(k.get(x, 0))) for x in ("margin", "theirs", "can"))
    return [f"their army is reckoned at {theirs} metal; ours with what we can still make in time is {abs(margin)} {'more' if margin >= 0 else 'short'}",
            f"this player could still make {can} metal of units in time"]


def chosen(L):
    """Every decision that has a place on the map, as it was made, for the page's *Decisions* layer: [second, our team, what (attack, defend,
    hunt, build, grow, guard), x, z, from x, from z, how many of ours, the kind aimed at or built, what it was forecast to bring, what to cost,
    the seconds it was given, the second it ended, why it ended, the reasons]. Brings and costs are worth as the decision counts it, energy and time converted, never plain
    metal. Owner, 2027-01-01: "do you already mark your decisions on the map or not?" / "can you add reasoning too?" """
    who, rows, open_ = r"[^\n]*?@t(\d)", [], {}
    weighed = {}
    for f, u, text in L.all(r"\[ANV-PICK\] f=(\d+) u=(\d+) ([^\n]*)", "ANV-PICK"):
        weighed.setdefault(u, []).append((int(f), text))
    for g in L.all(r"\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to \((-?\d+),(-?\d+)\) v=\S+ (\S+) worth=(-?\d+)[^\n]*?fell=(-?\d+)[^\n]*? loss=(-?\d+)[^\n]*? held=(-?\d+)[^\n]*? t=(\d+) us=(\d+) them=(\d+)[^\n]*?from=\((-?\d+),(-?\d+)\)" + who, "ANV-RAIDP"):
        f, n, x, z, code, worth, fell, loss, held, t, us, them, fx, fz, team = g
        rows.append([int(f) / 30, int(team), "attack", int(x), int(z), int(fx), int(fz), int(n), code, int(worth) + int(fell), int(loss), int(t), None, "",
                     [f"strength there: ours {us}, theirs {them}", f"the target is worth {worth}, their defenders expected to fall {fell}",
                      f"these units would otherwise bring {held} elsewhere"]])
    for f, x, z, why, team in L.all(r"\[ANV-RAIDP\] f=(\d+) end n=\d+ [^\n]*?spot \((-?\d+),(-?\d+)\): ([^\n]*?)(?: here=| odds=| party=| (?=@t))[^\n]*?@t(\d)", "ANV-RAIDP"):
        mine = [r for r in rows if r[2] == "attack" and r[1] == int(team) and r[3:5] == [int(x), int(z)] and r[0] <= int(f) / 30 and r[12] is None]
        if mine:
            mine[-1][12], mine[-1][13] = int(f) / 30, why.strip()
    for f, n, x, z, foes, saved, kills, cost, team in L.all(r"\[ANV-RAIDP\] f=(\d+) home n=(\d+) at=\((-?\d+),(-?\d+)\) foes=(\d+)[^\n]*? saved=(-?\d+) kills=(-?\d+) cost=(-?\d+)" + who, "ANV-RAIDP"):
        rows.append([int(f) / 30, int(team), "defend", int(x), int(z), None, None, int(n), f"{foes} of theirs", int(saved) + int(kills), int(cost), None, None, "",
                     [f"saves {saved} of ours, kills {kills} of theirs, costs {cost}"]])
    # a hunt is weighed again every few seconds: one row a raider a minute
    for f, code, uid, x, z, n, saved, loss, t, us, them, team in L.all(r"\[ANV-HUNT\] f=(\d+) (\w+) #(\d+) at \((-?\d+),(-?\d+)\) n=(\d+) saved=(-?\d+) loss=(-?\d+) t=(\d+) us=(\d+) them=(\d+)" + who, "ANV-HUNT"):
        if int(f) - open_.get((uid, team), -1800) >= 1800:
            open_[uid, team] = int(f)
            rows.append([int(f) / 30, int(team), "hunt", int(x), int(z), None, None, int(n), code, int(saved), int(loss), int(t), None, "",
                         [f"left alone it would take {saved} from us", f"strength: ours {us}, its {them}"]])
    for f, u, code, x, z, v, t, team in L.all(r"\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@(-?\d+),(-?\d+) v=(-?\d+) t=([\d.]+)" + who, "ANV-GO"):
        rows.append([int(f) / 30, int(team), "build", int(x), int(z), None, None, 1, code, int(v), None, round(float(t)), None, "",
                     build_why(weighed.get(u, []), int(f), f"{code}@{x},{z}")])
    for f, what, said, team in L.all(r"\[ANV-ROLE\] f=(\d+) (grows|arms|guards)([^\n]*?)@t(\d)", "ANV-ROLE"):
        rows.append([int(f) / 30, int(team), {"grows": "grow", "arms": "arm"}.get(what, "guard"), None, None, None, None, None, "", None, None, None, None, "", role_why(what, kv(said))])
    for r in rows:
        r[8] = hum(r[8]) if r[8] and " " not in r[8] else r[8]
    return sorted(rows, key=lambda r: r[0])


def decided(L):
    """What a log's writers built, made in their labs, chose for their builders and their army, where they scouted, and
    their minute checks: the rows the page draws as decisions. Given one team's log (`Own`), that team's alone."""
    built = [[int(t), u] for u, t in L.all(r"\[ANV\] built (\S+) t=(\d+)s", "ANV")]
    fac = [[int(f) / 30, u, r] for f, u, r in L.all(r"\[ANV-FAC\] f=(\d+) execute (\S+) (\w+)", "ANV-FAC")]
    army = []
    for g in L.all(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)? \((-?\d+),(-?\d+)\) n=(\d+)([^\n]*)", "ANV-ARMY"):
        k = kv(g[6])
        army.append([int(g[0]) / 30, g[1], int(g[3]), int(g[4]), int(g[5]),
                     k.get("ours", 0), k.get("enemy", 0), k.get("budget", 0), k.get("unseen", 0),
                     int((re.search(r"@t(\d+)\s*$", g[6]) or [0, 0])[1])])   # which of our teams
    # the builders' choice: each pick line lists the options with their value; the best one is what was chosen
    picks = []
    for g in L.all(r"\[ANV-PICK\] f=(\d+)([^\n]*)", "ANV-PICK"):
        opts = re.findall(r"\| (\w+):(\S+?)@(-?\d+),(-?\d+) v=(-?[\d.]+)", g[1])
        if opts:
            best = max(opts, key=lambda o: float(o[4]))
            picks.append([int(g[0]) / 30, best[0], best[1], float(best[4]), len(opts)])
    scouts = [[int(f) / 30, int(x), int(z)] for f, x, z in L.all(r"\[ANV-SCOUT\] f=(\d+) send \S+ to \((-?\d+),(-?\d+)\)", "ANV-SCOUT")]
    checks = []
    for g in L.all(r"\[ANV-CHECK\] t=(\d+)m ([^\n]*)", "ANV-CHECK"):
        k = kv(g[1])
        k["t"] = int(g[0])
        checks.append(k)
    return {"built": built, "fac": fac, "armyd": army, "picks": picks, "scouts": scouts, "checkrows": checks, "chosen": chosen(L)}


def decisions(run, text, cfg):
    """Every decision Anarva logged, as series for the page: what it built, what each lab made, what the builders
    weighed and chose, what the army did and why, where scouts went, where units fled, how long each part thought,
    and the minute-by-minute check."""
    L = as_log(text)
    # a game played in memory writes no names: the unit names are the game's, the same in every run's list
    names = namelist(os.path.join(cfg, "live_names.txt")) or all_names()
    flee = [[int(f) / 30, u, int(x), int(z)] for f, u, x, z in
            L.all(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ leave at \((-?\d+),(-?\d+)\)", "ANV-SAFE")]
    # the builders' fights back (the commander at base, rs218 on), drawn beside the leaves
    stand = [[int(f) / 30, u, int(x), int(z), int(float(hp))] for f, u, x, z, hp in
             L.all(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ fight at \((-?\d+),(-?\d+)\).*?hp=([\d.]+)", "ANV-SAFE")]
    think = []
    for g in L.all(r"\[ANV-TIME\] f=(\d+) ms per minute: ([^\n]*)", "ANV-TIME"):
        k = kv(g[1])
        think.append([int(g[0]) / 30] + [k.get(x, 0) for x in ("world", "safety", "builders", "factories", "army")])
    # the busiest part of the builders' and the army's work each game minute (`[ANV-TIME] jobs`, calls a minute): leanness
    # is a requirement (owner, 2026-12-08: "nothing is allowed to run 13k a minute"; v1a16 21:00 `tower.raid` 19,729)
    busy = []
    for g in L.all(r"\[ANV-TIME\] f=(\d+) jobs ms/calls: ([^\n]*)", "ANV-TIME"):
        # every part, the engine's questions (`q:`) too, as perf_check counts them; with all parts' calls summed (a nested
        # part under each name it carries: perf_check's `ALL_MAX`)
        ps = [(int(c), k, int(ms)) for k, ms, c in re.findall(r"(\S+?)=(\d+)/(\d+)", g[1])]
        if ps:
            c, k, ms = max(ps)
            busy.append([int(g[0]) / 30, k, c, ms, sum(x[0] for x in ps)])
    speed = pace(L)
    # every question asked in a game minute, of the engine or of our own code (owner, 2026-12-23: "add the display of
    # questions per minute to the live website too, so I can track it on the replays"): the minute's start, all of them,
    # those about walking distance, then who asked most walks. `ask.walk@X` is `ask.walk` split by asker, never added to it
    asks, minute = [], {}
    # our players' lines of one minute are added up: drawn one by one they zigzagged, and v1a212's worst minute read 771,555
    for f, ps, asked in asked_by(L):
        row = minute.setdefault((f + 900) // 1800 * 1800, {})
        for k, c in ps:
            if k in asked:
                row[k] = row.get(k, 0) + c
    for f, row in sorted(minute.items()):
        ps = list(row.items())
        if ps:
            who = sorted(((c, k.split("@", 1)[1]) for k, c in ps if k.startswith("ask.walk@")), reverse=True)[:3]
            asks.append([f / 30 - 60, sum(c for k, c in ps if "@" not in k), dict(ps).get("ask.walk", 0),
                         [[code_line(run, k), c] for c, k in who]])
    # queries and events a game minute (owner, 2026-12-08: "the most important chart should be queries per minute" /
    # "another chart: events per minute"): `[ANV-RATE]`; before it was logged, the offline `[ANV-ASK]` count of a sim
    rate = []
    # and the decisions (orders given) against those events: the decision gate's `rate` (owner, 2026-12-10: "1 DECISION
    # FOR EVERY 50 OBSERVATIONS"), the fifth field (None before `orders=` was logged)
    for g in L.all(r"\[ANV-RATE\] f=(\d+) q=(\d+) q_ms=(\d+) ev=(\d+)(?: orders=(\d+))? by=(\S*)", "ANV-RATE"):
        # each event kind as `kind:count` or, since the core times them, `kind:count/ms/ms` (v1a54): the count is read
        by = {k: int(v.split("/")[0]) for k, v in (x.split(":") for x in g[5].split(",") if ":" in x)}
        rate.append([int(g[0]) / 30, int(g[1]), int(g[2]), by,
                     int(g[4]) if g[4] else None, int(g[3])])
    if not rate:
        rate = [[(int(mm) + 1) * 60, int(n), 0, {}] for mm, n in L.all(r"\[ANV-ASK\] m=(\d+) asked=(\d+)", "ANV-ASK")]
    # the energy in use by origin, every 5 s (owner: "an energy draw chart on the web interface split by origin")
    euse = []
    for g in L.all(r"\[ANV-EUSE\] f=(\d+) ([^\n]*)", "ANV-EUSE"):
        k = kv(g[1])
        euse.append([int(g[0]) / 30] + [k.get(x, 0) for x in EUSE])
    # the wind as the engine reports it, and whether a turbine can be built here (owner: "the wind blow chart")
    wind = [[int(f) / 30, float(w)] for f, w in L.all(r"\[ANV-SIM\] f=(\d+) [^\n]*?\| wind now=(-?[\d.]+)", "ANV-SIM")]
    tb = (L.all(r"\| wind now=[^\n]*? turbines=(\w+)", "ANV-SIM") or [None])[0]
    st = (L.all(r"\[ANV-START\] box=\((-?\d+),(-?\d+)\)-\((-?\d+),(-?\d+)\) cands=(\d+) \S+ best=\((-?\d+),(-?\d+)\)", "ANV-START") or [None])[0]
    th = (L.all(r"\[ANV-THEIRSTART\] box centre \((-?\d+),(-?\d+)\) assumed start \((-?\d+),(-?\d+)\)", "ANV-THEIRSTART") or [None])[0]
    plan = {}
    if st:
        plan["box"] = [int(v) for v in st[:4]]
        plan["cands"] = int(st[4])
        plan["best"] = [int(st[5]), int(st[6])]
    if th:
        plan["theirs"] = [int(th[2]), int(th[3])]
    # the start search's own clock, ms a part (`[ANV-START] ms start_all=209/416 ...`: ms / calls): it runs before frame 0
    sm = (L.all(r"\[ANV-START\] ms ([^\n]*)", "ANV-START") or [None])[0]
    if sm:
        plan["ms"] = {k: int(v.split("/")[0]) for k, v in re.findall(r"(start_\w+)=(\d+/\d+)", sm[0])}
    return {"names": names, **decided(L),
            "flee": flee, "stand": stand, "think": think, "busy": busy, "speed": speed, "plan": plan,
            "rate": rate, "asks": asks, "churn": churn(run, L, os.path.dirname(os.path.dirname(cfg))), "euse": euse, "wind": wind, "turbines": tb[0] if tb else None}


def ground(run):
    """The map's heights from the harness (once a game): size, cell, name and the grid."""
    p = mapfile(run)
    if p is None:  # a game with no map file (one played in memory): no ground, as for a missing file
        raise FileNotFoundError(run)
    at, hit = _mark(p), _GROUND.get(p)
    if hit and hit[0] == at:
        return hit[1]
    with open(p, encoding="utf-8", errors="replace") as fh:
        first = fh.readline().split(" ", 3)
        grid = [[int(float(v)) for v in ln.split()] for ln in fh if ln.strip()]
    g = {"x": int(first[0]), "z": int(first[1]), "step": int(first[2]), "name": first[3].strip(), "h": grid}
    _GROUND[p] = (at, g)
    return g


_DRAWING = threading.Lock()


def map_png(run, folder=None):
    """The map's own picture as the game's lobby shows it, for the page to draw the units on: made once a map by
    `map_picture.py` and kept in runs/maps. Empty where the map isn't installed: the page then draws the heights."""
    name = ground(run)["name"]
    out = os.path.join(folder or os.path.join(ROOT, "runs", "maps"), re.sub(r"[^\w. -]", "_", name) + ".png")
    with _DRAWING:   # two viewers asking at once make it once
        if not os.path.exists(out):
            subprocess.run([sys.executable, "-P", os.path.join(ROOT, "tools", "map_picture.py"), name, out],
                           capture_output=True, timeout=60)
    if not os.path.exists(out):
        return b""
    with open(out, "rb") as fh:
        return fh.read()


_SRC = {}


def sources():
    """Each log tag -> the source files that write it (core-rs/src), so every subsystem's lines name their subsystem."""
    if _SRC:
        return _SRC
    got = {}
    for p in glob.glob(os.path.join(ROOT, "core-rs", "src", "**", "*.rs"), recursive=True):
        with open(p, encoding="utf-8", errors="replace") as fh:
            for tag in set(re.findall(r"\[(ANV-[A-Z0-9-]+)\]", fh.read())):
                got.setdefault(tag, []).append(os.path.relpath(p, os.path.join(ROOT, "core-rs", "src")).replace("\\", "/"))
    _SRC.update(got)
    return _SRC


def overview(run):
    """Everything done on a run: every subsystem's log (each [ANV-*] tag: who writes it, how many lines, per minute), the
    harness's own lines, and every tool's output kept by tools/overview.py and swing.py (owner, 2026-12-01: "all work done
    on a replay should be in that page as an overview, every subsystem logged, every tool used")."""
    base = os.path.join(RUNS, *(run or "-").split("/"))
    tags = {}
    # the counts of a log that hasn't grown since are kept: counted again after each start of the server, v1a268's took 60 s
    at = _mark(log_path(os.path.join(base, "g00")))
    was = kept(run, "live_tags.pkl") if at else None
    if was and was["at"] == at:
        tags = was["tags"]
    elif at:
        G = game(run)
        with G.lock:   # the counts were made while the log was read; what it gained since is read now
            if G.log.feed():
                G.files.clear()
                G.snap.clear()
            tags = {t: {"n": e["n"], "per_min": dict(e["per_min"])} for t, e in G.log.tags.items()}
            G.log.settle()
        keep(run, "live_tags.pkl", {"at": at, "tags": tags})
    src = sources()
    for t in src:  # a subsystem that wrote nothing this game is shown too: silence is a finding
        tags.setdefault(t, {"n": 0, "per_min": {}})
    subs = [{"tag": t, "n": e["n"], "src": sorted(src.get(t, []), key=lambda f: (not f.startswith("brain/"), f)),
             "per_min": e["per_min"]} for t, e in tags.items()]
    subs.sort(key=lambda x: (x["src"][:1] or ["~"], -x["n"]))
    tools = []
    idx = os.path.join(base, "overview", "index.json")
    if os.path.exists(idx):
        with open(idx, encoding="utf-8") as fh:
            for e in json.load(fh):
                p = os.path.join(base, "overview", e["name"] + ".txt")
                if os.path.exists(p):
                    with open(p, encoding="utf-8", errors="replace") as tf:
                        e["text"] = tf.read()
                tools.append(e)
    # outputs the game's own run leaves (swing.py's post-game), when overview.py hasn't rerun that tool
    have = {e["name"] for e in tools}
    extra = [("swing", "the swing stop: every stat sampled and our decisions before the stop", os.path.join(RUNS, *(run + ".swing.txt").split("/"))),
             ("results", "the game's result as the harness recorded it", os.path.join(base, "results.json")),
             ("check_game", "the checklist (written by swing.py after the game)", os.path.join(base, "check_game.txt")),
             ("blind", "the blind view of our losses (written by swing.py after the game)", os.path.join(base, "blind.txt")),
             ("capture", "the deep capture's run log", os.path.join(RUNS, *(run + ".capture.txt").split("/")))] if run else []
    for name, what, p in extra:
        if name not in have and os.path.exists(p):
            with open(p, encoding="utf-8", errors="replace") as fh:
                tools.append({"name": name, "what": what, "cmd": ("runs/" + os.path.relpath(p, RUNS)).replace("\\", "/"), "rc": 0,
                              "at": time.strftime("%Y-%m-%d %H:%M", time.localtime(os.path.getmtime(p))), "text": fh.read()})
    return {"run": run, "subsystems": subs, "tools": tools}


def loglines(run, tag):
    """Every line of one subsystem's log, by its tag with or without the `ANV-` (`/api` said `ARMY` and only `ANV-ARMY`
    answered)."""
    log = log_path(os.path.join(RUNS, *(run or "-").split("/"), "g00"))
    if not os.path.exists(log) or not re.fullmatch(r"[A-Z0-9-]+", tag or ""):
        return {"lines": []}
    keys = ["[" + tag + "]"] + ([] if tag.startswith(("ANV", "HARNESS")) else ["[ANV-" + tag + "]"])
    with open(log, encoding="utf-8", errors="replace") as fh:
        return {"lines": [ln.rstrip("\n") for ln in fh if any(k in ln for k in keys)]}


# perf_check's limits on calls a game minute (tools/perf_check.py): any one part under 390 (`PART_MAX`; owner, 2026-12-22), all
# parts together 35,000 a game minute (`ALL_MAX`; owner, 2026-12-10, 250 a second)
# +20% (the owner, 2026-12-14), then to 35,000 (owner, 2026-12-15: "move it form 18000 to 35000"). Read from there, so
# the page and the gate can't differ; so too which counts are questions (`calls_gate.is_question`)
import game_files  # noqa: E402
import indicators  # noqa: E402
import question_counts  # noqa: E402
from calls_gate import is_question  # noqa: E402
from perf_check import ALL_MAX, PART_MAX  # noqa: E402


def gate_judge(run):
    """`gates_back.judge` on one run, with the runs folder this server was given. For another folder than the
    repository's own, nothing is written beside the games and no memory game is played for the judging (the decision
    gate's twin): a second page looks on, it doesn't work there."""
    import decision_gate
    import gates_back
    import stop_gates
    if os.path.normcase(os.path.abspath(RUNS)) != os.path.normcase(os.path.join(ROOT, "runs")):
        import composition
        base, mine = os.path.dirname(os.path.abspath(RUNS)), CACHE or tempfile.gettempdir()
        for m in (stop_gates, decision_gate, gates_back):
            m.ROOT = base
        stop_gates.DB, stop_gates.DEEP = os.path.join(RUNS, "replays.db"), os.path.join(RUNS, "replays_deep.db")
        composition.DB = type(composition.DB)(RUNS) / "replays.db"
        gates_back.RUNS = RUNS
        for m, was, fn in ((stop_gates, "FAULT_CACHE", "fault_parts.json"), (decision_gate, "BOOK", "concept_book.json")):
            # the gates compare with what the games before did: a copy of their book is read and written, never theirs
            if os.path.exists(os.path.join(RUNS, fn)):
                shutil.copyfile(os.path.join(RUNS, fn), os.path.join(mine, fn))
            setattr(m, was, os.path.join(mine, fn))
        decision_gate.twin = lambda add, path: None
    log = os.path.join(RUNS, *run.split("/"), "g00", "infolog.txt")
    return [list(f) for f in gates_back.judge(log)] if os.path.isfile(log) else []


_JUDGED = Kept(40)   # run -> {"at": what was judged (_gates_at), "f": the game's seconds then, "faults": [...]}
_JUDGING = set()     # the one run being judged now


def _gates_at(run):
    """What a judging holds for: the log as it stood and the gate tools as they are."""
    return (_mark(os.path.join(RUNS, *run.split("/"), "g00", "infolog.txt")),
            *(_mark(os.path.join(ROOT, "tools", t)) for t in ("stop_gates.py", "decision_gate.py", "issue_gates.py", "gates_back.py")))


def gates_kept(run):
    """The Gates view with what was last judged, and a new judging begun when that no longer holds: a finished game once,
    a live one when it has played another minute. Judging reads the whole log through every gate (v1a77 at 50:00: ~100 s),
    so it runs in a process of its own, one at a time, at a lower priority than the game being played: in the server it
    held every other answer up, and a live game was judged again at every line of its log."""
    was = _JUDGED.get(run)
    if was is None:
        was = kept(run, "live_gates.pkl")
        if was:
            _JUDGED[run] = was
    now = _gates_at(run)
    if not (was and was["at"] == now):
        t = _clock(run)
        if not was or was["at"][1:] != now[1:] or not playing(run) or abs(t - was["f"]) >= 60:
            with _LOCK:
                start = not _JUDGING and not was_failed(run, now)
                if start:
                    _JUDGING.add(run)
            if start:
                threading.Thread(target=_judge, args=(run, now, t), daemon=True).start()
    v = gate_rows(run, was["faults"] if was else [])
    v["judged_at"] = was["f"] if was else None
    if not (was and was["at"] == now) and not was_failed(run, now):
        v["judging"] = True
    if _FAILED.get(run, (None,))[0] == now:
        v["error"] = _FAILED[run][1]
    return v


_FAILED = Kept(40)   # run -> (what was judged, why it could not be): not tried again until one of them changes


def was_failed(run, now):
    return _FAILED.get(run, (None,))[0] == now


def _clock(run):
    """The game second a run's views have reached."""
    got = _MEMO.get(run)
    p = (got[1].get("pts") or []) if got else []
    return p[-1]["t"] if p else 0


def _judge(run, at, t):
    try:
        cmd = [sys.executable, "-I", os.path.abspath(__file__), "--judge", run]
        p = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=1200,
                           creationflags=getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0))
        got = next((ln for ln in reversed(p.stdout.splitlines()) if ln.startswith("FAULTS ")), None)
        if got is None:
            raise RuntimeError((p.stderr.strip().splitlines() or ["no answer"])[-1][:300])
        _JUDGED[run] = {"at": at, "f": t, "faults": json.loads(got[7:])}
        if outcome(run):
            keep(run, "live_gates.pkl", _JUDGED[run])
    except Exception as e:  # said on the card, never a silent pass
        _FAILED[run] = (at, f"the gates could not be judged: {e}")
    finally:
        _JUDGING.discard(run)


def gate_view(run):
    """The Gates view judged here and now, for a tool on the command line that waits for it."""
    now = _gates_at(run)
    was = _JUDGED.get(run) or kept(run, "live_gates.pkl")
    if not (was and was["at"] == now):
        was = _JUDGED[run] = {"at": now, "f": _clock(run), "faults": gate_judge(run)}
    return dict(gate_rows(run, was["faults"]), judged_at=was["f"])


def gate_rows(run, faults):
    """Every gate on this game and across every finished game (owner, 2026-12-11: "the gates are not represented well
    on" the page). This game's `faults` are `gates_back.judge`'s, the same as the backward run over every game: the stop
    gates (each one alone refuses an install; none ends a game since 2026-12-17), the decision gates and the issue gates.
    Across games, from `runs/gates_back_sum.json` (written by `python -I tools/gates_back.py`): how many real and
    in-memory games fail each gate and the latest. A row per gate, failing ones first; `blind` is a record that can't
    judge, never a pass. Shown by the page's Gates card and `/api/view/gates`; its faults feed `flags()`."""
    import decision_gate
    import stop_gates
    try:
        with open(os.path.join(RUNS, "gates_back_sum.json")) as fh:
            sm = json.load(fh)
    except (OSError, ValueError):
        sm = {"gates": [], "n_real": 0, "n_sim": 0, "at": 0}
    across = {(g["tool"], g["gate"]): g for g in sm["gates"]}
    by = {}
    for f in faults:
        by.setdefault((f[0], f[1]), []).append(f)
    # the decision gate runs the stop gates again under the same names (spill, boost, flee, duplab, comp, stall): one row
    # per gate, the stop gate's
    keys = [k for k in dict.fromkeys([*across, *by])
            if not (k[0] == "decision" and k[1] in stop_gates.GATES and k[1] != "blind")]

    def kind(tool, gate):
        if tool == "stop":
            return "refuses the install"
        if tool == "decision" and gate in decision_gate.ZERO:
            return "held at 0"
        return "ratchet" if tool == "decision" else "issue"
    rows = []
    for tool, gate in keys:
        mine, a = by.get((tool, gate), []), across.get((tool, gate), {})
        rows.append({"tool": tool, "gate": gate, "kind": kind(tool, gate),
                     "result": ("blind" if gate == "blind" else "fail") if mine else "pass",
                     "when": mine[0][2] if mine else "", "what": mine[0][3] if mine else "",
                     "evidence": mine[0][4] if mine else "", "times": len(mine),
                     "real": a.get("real", 0), "sim": a.get("sim", 0), "latest": a.get("latest", "")})
    order = {"fail": 0, "blind": 1, "pass": 2}

    def secs(w):   # "m:ss" to seconds; a fault with no time last
        m, _, ss = (w or "").partition(":")
        return int(m) * 60 + int(ss) if m.isdigit() and ss.isdigit() else 1 << 30
    # failing first, those that refuse the install first, each in the order the game met them; the rest by how often they fail
    rows.sort(key=lambda r: (order[r["result"]], r["tool"] != "stop", secs(r["when"]), -(r["real"] + r["sim"])))
    return {"rows": rows, "faults": faults, "n_real": sm.get("n_real", 0), "n_sim": sm.get("n_sim", 0),
            "across_at": sm.get("at", 0)}


def folded(F, names):
    """Flags that say the same of another unit, place or minute, as one: how many (`n`), the first of them as its evidence,
    and every one in `each` ([when, what, evidence]). The same fault told by two gate tools counts once. v1a165, 2026-12-26:
    717 flags, 187 of them "more than one decision per 50 observations", hid the few faults that cost the game."""
    unit = re.compile(r"\b(%s)\b(?: ?#\d+)?" % "|".join(sorted(map(re.escape, names), key=len, reverse=True))) if names else None
    rows, seen = {}, set()
    for f in F:
        one = (f.get("when"), f["what"], f.get("evidence"))
        s = re.sub(r"\(-?\d+, ?-?\d+\)", "(\u2026)", unit.sub("a unit", f["what"]) if unit else f["what"])
        r = rows.setdefault(re.sub(r"#?\d[\d:.,]*", "\u2026", s), dict(f, what=s, n=0, parts=[], each=[]))
        if f["part"] not in r["parts"]:
            r["parts"].append(f["part"])
        if one not in seen:
            seen.add(one)
            r["each"].append(list(one))
    out = []
    for key, r in rows.items():
        whats = {e[1] for e in r["each"]}
        r.update(n=len(r["each"]), part=", ".join(r.pop("parts")), what=key if len(whats) > 1 else whats.pop())
        if r["n"] == 1:
            del r["each"]
        out.append(r)
    return out


def flat(P, back=300):
    """The stretches, a minute or longer, in which our side made no more metal a minute than `back` seconds before while theirs
    made more: [(from, to, (ours, theirs) a minute before it, (ours, theirs) at its end)]. From the running total of metal made:
    the income of one look jumps with every wreck reclaimed (v1a159 read 30 against 64 off one spike)"""
    Q = [p for p in P if all((p.get(k) or {}).get("m_prod") is not None for k in ("us", "them"))]
    T = [p["t"] for p in Q]

    def made(t, k):
        a, b = (Q[max(0, bisect.bisect_right(T, x) - 1)][k]["m_prod"] for x in (t - back, t))
        return (b - a) * 60 / back

    runs, last = [], None
    for t in T:
        if t - 2 * back < T[0]:
            continue
        if made(t, "us") <= made(t - back, "us") and made(t, "them") > made(t - back, "them"):
            if runs and runs[-1][1] == last:
                runs[-1][1] = t
            else:
                runs.append([t, t])
        last = t
    return [(a, b, *(tuple(made(x, k) for k in ("us", "them")) for x in (a - back, b))) for a, b in runs if b - a >= 60]


def first_labs(text, teams):
    """When each player of ours had its first lab standing, in seconds; None for one that has none yet. By team, a team game only."""
    T, out = techdefs(), {str(n): None for n in teams}
    for u, t, who in as_log(text).all(r"\[ANV\] built (\S+) t=(\d+)s(?: @t(\d+))?", "ANV"):
        if who in out and out[who] is None and T.get(u, (1, False, False))[1]:
            out[who] = int(t)
    return out


def flags(D):
    """What is wrong in this game, read off the page's own views (owner, 2026-12-08: "everything that is displayed on the web
    interface should be available through some api so you can read it because obviously you need guidance"). Each flag:
    {part, what, evidence, when}; measured against the harness truth (what we thought the enemy had) or the same-map 1v1
    winners (topics), never BARb. Read by `/api/flags`, the page's "What is wrong" card and `tools/stances.py`."""
    if D.get("own"):   # what each team decided is judged by its own lines, the rest once for the side
        side = flags(dict(D, own=None, stances={}))
        told, tape_ = {f["what"] for f in side}, D.get("tape")
        team = [dict(f, what=f"team {n}: {f['what']}") for n, o in D["own"].items()
                for f in flags({"pts": D.get("pts"), "tape": tape_, "stances": o["stances"]}) if f["what"] not in told]
        return sorted(side + team, key=lambda f: f["part"].endswith(" gate"))
    out = []
    S, P = D.get("stances") or {}, D.get("pts") or []

    def mm(t):
        return f"{int(t) // 60}:{int(t) % 60:02d}"

    truth = [(p["t"], p["them"]["army"], (p.get("us") or {}).get("army")) for p in P
             if p.get("them") and p["them"].get("army") is not None]

    def at(t):
        best = (None, None)
        for tt, v, u in truth:
            if tt <= t:
                best = (v, u)
        return best

    # our economy stood still while theirs grew: in each of the 4v4s lost in v1a160 and v1a162-165 it began and lasted to the
    # end (v1a165 from 40:40, 20,439 to 7,401 metal a minute, theirs 24,878 to 45,826), in the won v1a87, 95 and 161 never
    for a, b, was, now in flat(P):
        out.append({"part": "economy", "what": "our economy stood still while theirs grew", "when": mm(a),
                    "evidence": f"until {mm(b)}: metal made a minute {was[0]:,.0f} to {now[0]:,.0f}, theirs {was[1]:,.0f} to {now[1]:,.0f}"})
    # one player far behind the others with its first lab: it makes no unit till then and its metal lies there. v1a232's T1 at 9:15,
    # the others by 1:13; v1a231's T3 at 5:50, the others by 1:20; the four within 1:15 of each other in v1a228-230
    L, now = D.get("first_labs") or {}, max((p["t"] for p in P), default=0)
    late = sorted((now if v is None else v, n, v) for n, v in L.items())
    if len(late) > 1 and late[-2][2] is not None and late[-1][0] > 2 * max(late[-2][0], 120):
        t, n, v = late[-1]
        out.append({"part": "labs", "what": f"player {n} had no lab long after the others", "when": mm(late[-2][0]),
                    "evidence": (f"its first at {mm(t)}" if v is not None else f"none by {mm(t)}") + f", the others' by {mm(late[-2][0])}"})
    # the heavier army stayed at home (owner, 2026-12-26: "you tend to stand passively the whole game"): over the points where
    # ours was at least a fifth heavier (as watch.py counts it), less of it was on their half than of theirs on ours
    H = [p for p in P if (p.get("us") or {}).get("fwd") is not None and (p.get("them") or {}).get("fwd") is not None
         and p["us"].get("army", 0) >= 1.2 * p["them"].get("army", 0) > 0]
    if H:
        ours, theirs = (sum(p[k]["fwd"] for p in H) / len(H) for k in ("us", "them"))
        if ours < theirs:
            out.append({"part": "army", "what": "the heavier army stayed at home",
                        "evidence": f"at least a fifth heavier for {len(H) * STEP / 1800:.0f} minutes, {ours:.0f}% of it on "
                                    f"their half; {theirs:.0f}% of theirs was on ours", "when": mm(H[0]["t"])})
    # nothing repaired while build power stood unused: the Comet Catcher 1v1 winners repair their towers, Solars and
    # constructors (ea25036b's commander, 18a2046b's Construction Vehicles in the fight at 11-12:00; runs/replays_deep.db
    # `d_cmd` REPAIR); v1a22 repaired 0 hp with 63% of its build power unused (`repair_pick`, econ.rs)
    for tt in D.get("totals") or []:
        if tt.get("side") == "us" and tt.get("bp_s") and tt.get("rep_hp") is not None:
            used = (tt.get("bp_used_s") or 0) / tt["bp_s"]
            if tt["rep_hp"] <= 0 and used < 1 and (tt.get("lost_n") or 0) > 0:
                out.append({"part": "builders", "what": "repaired nothing while build power stood unused",
                            "evidence": f"rep_hp=0, build power used {used:.0%}, {tt.get('lost_n', 0):.0f} units lost",
                            "when": mm(tt.get("t") or 0)})
    # the start search's wall clock before frame 0: a tool setting, one second (v1a23 0.9 s; v1a24 25.3 s, `start_route`
    # 25,343 ms, both model commanders routed over the whole map; 30cee78 bounded the route, 187 ms in memory)
    ms = ((D.get("plan") or {}).get("ms") or {})
    # (`start_all` holds the others)
    if ms.get("start_all", 0) > 1000:
        parts = {k: v for k, v in ms.items() if k != "start_all"}
        top = max(parts, key=parts.get) if parts else "start_all"
        out.append({"part": "start", "what": "the start search ran over a second before frame 0",
                    "evidence": f"{ms['start_all'] / 1000:.1f} s in all, {top} {ms.get(top, 0)} ms", "when": "0:00"})
    A = S.get("army") or []
    # the army held back while it was the larger army (metal, from the harness), and what it reckoned they had
    held, lead, first, ratios = 0, [], None, []
    for i, a in enumerate(A):
        dt = (A[i + 1][0] if i + 1 < len(A) else a[0] + 5) - a[0]
        tr, us = at(a[0])
        if tr and len(a) > 8 and a[8] is not None:
            ratios.append((a[0], a[8] / tr, a[8], tr))
        if tr is not None and us and us > tr and a[1] in ("defend", "retreat"):
            held += dt
            first = first if first is not None else a[0]
            lead.append(us / max(1, tr))
    if held >= 60:
        out.append({"part": "army", "what": f"held home ({mm(held)}) while the larger army",
                    "evidence": f"our army metal over theirs by up to {max(lead):.1f}x while on defend/retreat", "when": mm(first)})
    if ratios:
        hi = [r for r in ratios if r[1] >= 1.5]
        lo = [r for r in ratios if r[1] <= 1 / 1.5]
        for part, what, rs in (("army", "reckoned their army larger than it was", hi),
                               ("army", "reckoned their army smaller than it was", lo)):
            if rs:
                worst = max(rs, key=lambda r: abs(math.log(max(r[1], 1e-6))))
                out.append({"part": part, "what": what,
                            "evidence": f"reckoned metal (budget=) off the truth by 1.5x or more on {len(rs)} of {len(ratios)} "
                                        f"looks; worst {worst[2]:.0f} against {worst[3]:.0f} at {mm(worst[0])}",
                            "when": mm(rs[0][0])})
    # stance thrash: the army decided anew (stance or target, a line not `kept`) on a third of its looks or more in a
    # minute, each stance held under three looks: less than its order takes to form up and walk. v1a17 12:00-20:00, 23-32
    # changes a minute between defend, intercept and retreat while the base fell; v1a16 (won), at most 13 a minute
    per = {}
    for a in A[1:]:
        m = int(a[0]) // 60
        looks, ch = per.get(m, (0, 0))
        per[m] = (looks + 1, ch + (a[10] if len(a) > 10 else 0))
    thrash = sorted(m for m, (looks, ch) in per.items() if looks >= 3 and 3 * ch >= looks)
    if thrash:
        w = max(thrash, key=lambda m: per[m][1])
        out.append({"part": "army", "what": f"stance or target changed on a third of its looks or more in {len(thrash)} minute(s)",
                    "evidence": f"worst {mm(w * 60)}: {per[w][1]} changes in {per[w][0]} looks; minutes "
                                + ", ".join(mm(m * 60) for m in thrash[:8]),
                    "when": mm(thrash[0] * 60)})
    # the most lost in one minute (harness lost_m: every unit of ours destroyed, the army's net metal hides it while the
    # lab replaces it: v1a14 11:00-12:00 lost 2697 metal and 34 units while the army's metal fell 720)
    L = [(p["t"], p["us"].get("lost"), p["us"].get("lost_n"), p["us"].get("army")) for p in P
         if p.get("us") and p["us"].get("lost") is not None]
    worst = None
    for i, (t0, l0, n0, a0) in enumerate(L):
        for t1, l1, n1, a1 in L[i + 1:]:
            if t1 - t0 > 60:
                break
            if worst is None or l1 - l0 > worst[0]:
                worst = (l1 - l0, t0, t1, (n1 or 0) - (n0 or 0), a0)
    if worst and worst[4] and worst[0] >= 0.5 * worst[4]:
        st = [a for a in A if a[0] <= worst[1]]
        where = f" while {st[-1][1]} at ({st[-1][6]},{st[-1][7]})" if st else ""
        out.append({"part": "army", "what": f"lost {worst[0]:.0f} metal of units and buildings ({worst[3]:.0f}) in {worst[2] - worst[1]:.0f} s",
                    "evidence": f"{worst[0] / worst[4]:.1f}x the army's {worst[4]:.0f} metal at the start{where}",
                    "when": mm(worst[1])})
    # the raid planner
    R = S.get("raids") or []
    if R:
        beaten = [r for r in R if "beaten" in (r[7] or "")]
        share = sum(r[2] / max(1, r[3]) for r in R) / len(R)
        out.append({"part": "raids", "what": f"{len(beaten)} of {len(R)} parties beaten where they stood",
                    "evidence": f"a party is on average {100 * share:.0f}% of the army", "when": mm(R[0][0])})
    # flapping: the same unit told to leave over and over
    F = S.get("flee") or []
    if F:
        mins = max(1, (F[-1][0] - F[0][0]) / 60)
        st = S.get("stay") or []
        out.append({"part": "builders", "what": f"{len(F)} retreat orders ({len(F) / mins:.0f} a minute), {len(st)} kept at work",
                    "evidence": "builders leave and come back instead of working; see Builders fled "
                                "([ANV-SAFE] leave against stay)", "when": mm(F[0][0])})
    # kept at work to die: a builder lost within a second of its last stay (v1a20: 30 of 38 builders lost; 399 of 711 stays
    # had no job, kept where they built nothing)
    st = S.get("stay") or []
    if st:
        last = {}
        for r in st:
            last[r[2]] = r
        gone = [(t, last[u]) for t, u in (D.get("tape") or {}).get("died") or [] if u in last and 0 <= t - last[u][0] <= 1]
        if gone:
            out.append({"part": "builders", "what": f"{len(gone)} builders lost within a second of being kept at work",
                        "evidence": "kept at their job under fire till dead: " + ", ".join(f"{r[1]} #{r[2]} {mm(t)}" for t, r in gone[:6])
                                    + " ([ANV-SAFE] stay, the tape's destroyed events)", "when": mm(gone[0][0])})
    # the economy
    E = S.get("econ") or []
    if E:
        end = max([p["t"] for p in P] + [E[-1][0]])
        short = sum(((E[i + 1][0] if i + 1 < len(E) else end) - e[0]) for i, e in enumerate(E) if e[1] != "nothing")
        out.append({"part": "economy", "what": f"short of something {100 * short / max(1, end - E[0][0]):.0f}% of the game",
                    "evidence": "builders' DECIDE lines", "when": mm(E[0][0])})
    # what the issues talk about, against the same-map winners at 5, 10 and 15 minutes
    T = D.get("topics") or {}
    # guard posts holding more of the army than the body (`stances.post_hold` [t, at posts, in the body]): a member is held
    # at a post only while it is worth more there than in the body, so posts that outnumber the body on a look mean that
    # rule read the body's worth low (v1a18 14:00-24:30: posts 13-39 units, the body 4-15, before the base fell)
    ph = [h for h in S.get("post_hold") or [] if h[1] > h[2]]
    if ph:
        w = max(ph, key=lambda h: h[1] - h[2])
        out.append({"part": "army", "what": f"guard posts held more units than the body on {len(ph)} look(s): "
                                            f"{w[1]} at posts against {w[2]} in the body at {mm(w[0])}",
                    "evidence": "[ANV-POST] kept/at n= summed per look against [ANV-ARMY] n=; "
                                + ", ".join(f"{mm(h[0])} {h[1]}:{h[2]}" for h in ph[:6]),
                    "when": mm(ph[0][0])})
    # a part of our work run 390 times a minute or more, or all parts over 250 a second (tools/perf_check.py's limits): a
    # breach found in a game is fixed before the next game (CLAUDE.md, "Lean and event-based")
    over = [b for b in D.get("busy") or [] if b[2] >= PART_MAX]
    if over:
        w = max(over, key=lambda b: b[2])
        out.append({"part": "leanness", "what": f"{w[1]} ran {w[2]:,} times a game minute (limit: under {PART_MAX:,})",
                    "evidence": f"{len(over)} minute(s) over: "
                                + ", ".join(f"{mm(b[0] - 60)} {b[1]} {b[2]:,}" for b in over[:6]),
                    "when": mm(w[0] - 60)})
    over = [b for b in D.get("busy") or [] if len(b) > 4 and b[4] > ALL_MAX]
    if over:
        w = max(over, key=lambda b: b[4])
        out.append({"part": "leanness", "what": f"all parts ran {w[4]:,} times a game minute (limit {ALL_MAX:,})",
                    "evidence": f"{len(over)} minute(s) over: " + ", ".join(f"{mm(b[0] - 60)} {b[4]:,}" for b in over[:6]),
                    "when": mm(w[0] - 60)})
    for key, iss, title, *_ in T.get("defs") or []:
        us = (T.get("us") or {}).get(key)
        for m in (5, 10, 15):
            t = m * 60
            ws = [w for w in T.get("winners") or [] if w[1] >= t]
            wv = []
            for w in ws:
                s = [v for tt, v in (w[2].get(key) or []) if tt <= t]
                if s:
                    wv.append(s[-1])
            ov = [v for tt, v in (us or []) if tt <= t]
            if wv and ov and ov[-1] < min(wv):
                out.append({"part": "issues " + iss, "what": f"{title} below every same-map winner",
                            "evidence": f"ours {ov[-1]:g} against {min(wv):g}-{max(wv):g}", "when": f"{m}:00"})
                break
    # a version judged on fewer than 4 games, or set against another over fewer than 4 shared seeds (owner, 2026-12-17:
    # "yes you should play one version at least 4 times, set it in stone"; od63's first seeds 0-9 read better in trade
    # and worse in results against od62)
    V = D.get("version") or {}
    if V and not V.get("ok"):
        out.append({"part": "version", "what": f"version {V.get('version')} played {V.get('n', 0)} of {V.get('need')} games: no verdict yet",
                    "evidence": V.get("why") or f"{V.get('wins', 0)} won, {V.get('losses', 0)} lost, {V.get('playing', 0)} with no result yet (playing, or ended undecided)",
                    "when": ""})
    for c in V.get("compared") or []:
        if not c["ok"]:
            out.append({"part": "version", "what": f"compared with {c['version']} over {c['n']} shared seeds, under {V.get('need')}",
                        "evidence": "seeds " + ",".join(map(str, c["seeds"])), "when": ""})
    # every gate (stop, decision, issue) on this game, as last judged (gates_kept)
    for tool, gate, when, what, ev in (D.get("gates") or {}).get("faults") or []:
        out.append({"part": f"{tool} gate", "gate": gate, "what": what, "evidence": ev, "when": when})
    return out


def api(path, q):
    """Everything on the page as an API, for whoever reads it without the page (the AI's developer first): `/api` lists
    it; `/api/flags` what is wrong; `/api/view/<key>` one view of `data.json` (`?at=m:ss` cuts its time rows there);
    `/api/text/<tool>` a tool's text (its kept overview output; `?fresh=1` runs a Python tool again); `/api/log/<TAG>`
    the lines of one subsystem. Every query takes `?run=`."""
    run = a_run((q.get("run") or [""])[0])
    parts = [p for p in path.split("/") if p][1:]
    if not parts:
        D = data(run)
        if D.get("building"):  # a run never worked out: begun in the background (memo), asked again
            return {"run": D.get("run"), "building": D["building"]}
        import overview as ov
        r = D.get("run")
        return {"run": r, "runs": D.get("runs"), "flags": "/api/flags?run=" + str(r),
                "views": {k: ("list of %d" % len(v) if isinstance(v, list) else type(v).__name__) for k, v in D.items()},
                "view": "/api/view/<key>?run=%s[&at=m:ss]" % r,
                "text": {s[0]: s[1] for s in ov.steps(r)}, "text_url": "/api/text/<tool>?run=%s[&fresh=1]" % r,
                "walks": "/api/walks?run=%s&at=m:ss (where both sides' units were going)" % r,
                "logic": "/api/logic (how each thing is decided, what each gate fails on, what each log line means)",
                "log": "/api/log/<TAG>?run=%s (TAG e.g. ARMY or ANV-ARMY)" % r,
                "tags": sorted(e["tag"] for e in overview(r)["subsystems"])}
    if parts[0] == "flags":
        D, F = memo(run)
        if D.get("building"):
            return {"run": D.get("run"), "building": D["building"]}
        return {"run": D.get("run"), "result": D.get("result"), "flags": F}
    if parts[0] == "view" and len(parts) > 1:
        D = data(run)
        if D.get("building"):
            return {"run": D.get("run"), "building": D["building"]}
        v = D  # a dotted key reaches inside a view: stances.raids, topics.us.mex_up
        for k in parts[1].split("."):
            v = v.get(k) if isinstance(v, dict) else None
        at = (q.get("at") or [""])[0]
        if at and isinstance(v, list):
            mi, _, se = at.partition(":")
            t = int(mi) * 60 + int(se or 0)
            v = [r for r in v if not (isinstance(r, (list, tuple)) and r and isinstance(r[0], (int, float)) and r[0] > t)
                 and not (isinstance(r, dict) and isinstance(r.get("t"), (int, float)) and r["t"] > t)]
        return {"run": D.get("run"), "key": parts[1], "value": v}
    if parts[0] == "text" and len(parts) > 1:
        r = run or (runs() or [None])[0]
        import overview as ov
        step = next((s for s in ov.steps(r) if s[0] == parts[1]), None)
        if not step:
            return {"error": "no such tool", "tools": [s[0] for s in ov.steps(r)]}
        text = os.path.join(RUNS, *r.split("/"), "overview", parts[1] + ".txt")
        if (q.get("fresh") or [""])[0] or not os.path.exists(text):
            if step[2][0] != sys.executable and "python" not in os.path.basename(str(step[2][0])).lower():
                return {"error": "not kept and not a Python tool; run tools/overview.py " + r}
            p = subprocess.run(step[2], cwd=step[3], capture_output=True, text=True, encoding="utf-8", errors="replace",
                               timeout=600)
            return {"run": r, "tool": parts[1], "text": p.stdout + p.stderr, "fresh": True}
        with open(text, encoding="utf-8", errors="replace") as fh:
            return {"run": r, "tool": parts[1], "text": fh.read(), "fresh": False}
    if parts[0] == "logic":   # every decision, gate and log line as the wiki has them
        return indicators.logic()
    if parts[0] == "walks":   # where both sides' units were going at `?at=m:ss`
        mi, _, se = ((q.get("at") or ["0"])[0]).partition(":")
        return dict(walks(run or (runs() or [None])[0], int(mi) * 60 + int(se or 0)), run=run)
    if parts[0] == "log" and len(parts) > 1:
        return loglines(run, parts[1])
    return {"error": "unknown", "see": "/api"}


def PAGE():
    """The page, read fresh each request (a file object kept open returned it once and then empty pages)."""
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
        return fh.read()


def a_run(name):
    """A run's name as asked for, or None: a folder under runs/ or runs/sim/, never a path out of them."""
    if name and not re.fullmatch(r"(sim/)?[^/\\:*?\"<>|]+", name) or name in (".", "..") or (name or "").endswith("/.."):
        raise ValueError("no such run")
    return name or None


_SENT = Kept(12)   # (route, run) -> (mark, body, gzipped body): an answer nothing changed is not made again


class _Six(http.server.ThreadingHTTPServer):
    """The same server at this machine's IPv6 address."""
    address_family = socket.AF_INET6


def serve(port):
    """Serve this machine alone, at both its addresses: Windows asks `localhost` at ::1 first, and every new connection waited 0.2 s for
    the refusal (owner, 2027-01-01: "the page is so slow"; 0.214 s at localhost against 0.002 at 127.0.0.1)."""
    try:
        threading.Thread(target=_Six(("::1", port), H).serve_forever, daemon=True).start()
    except OSError:   # a machine without IPv6 has no such wait
        pass
    http.server.ThreadingHTTPServer(("127.0.0.1", port), H).serve_forever()


def cold(names, has):
    """Of the runs `names` (newest first) the `WARM` newest real games whose kept copy is missing or of an older form (`has` says)."""
    real = [r for r in names if re.fullmatch(r"v\d+a\d+", r)][:WARM]
    return [r for r in real if not has(r)]


def warm():
    """Work the newest real games out before anyone opens them, one after another, each in a process of its own: worked out inside the
    server, one of them held every other answer up for its 20 to 46 s. Each change of `FORM` makes all kept copies old at once."""
    for r in cold(runs(), lambda r: all(kept(r, n) is not None for n in ("live_gates.pkl", "live_tags.pkl"))):
        code = "import sys; sys.path.insert(0, sys.argv[1]); import live; live.data(sys.argv[2], wait=True); live.gate_view(sys.argv[2]); live.overview(sys.argv[2])"
        flags = getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0)
        subprocess.run([sys.executable, "-P", "-X", "utf8", "-c", code, os.path.join(ROOT, "tools"), r], creationflags=flags,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)


class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"   # one connection for the page's polls

    def answer(self, path, q):
        """(mark, body as a function, content type): the mark names the state answered from, None where there is none."""
        run = a_run((q.get("run") or [""])[0])
        js = lambda v: json.dumps(v, separators=(",", ":")).encode()  # noqa: E731
        if path == "/api" or path.startswith("/api/"):
            return None, lambda: json.dumps(api(path, q)).encode(), "application/json"
        if path.endswith("icons.json"):
            return None, lambda: js(icons()["table"]), "application/json"
        if "/icon/" in path:   # only a file the table names is read
            md5 = icons()["files"].get(urllib.parse.unquote(path.split("/icon/", 1)[1]))
            return None, lambda: game_files.held(md5) if md5 else b"", "image/png"
        if path.endswith("walks.json"):
            sec = (q.get("t") or ["0"])[0]
            return None, lambda: js(walks(run or (runs() or [None])[0], int(sec) if sec.isdigit() else 0)), "application/json"
        if path.endswith("map.png"):
            return _mark(mapfile(run) or ""), lambda: map_png(run), "image/png"
        if path.endswith("map.json"):
            return _mark(mapfile(run) or ""), lambda: js(ground(run)), "application/json"
        if path.endswith("overview.json"):
            return None, lambda: js(overview(run)), "application/json"
        if path.endswith("logic.json"):
            return None, lambda: js(indicators.logic()), "application/json"
        if path.endswith("log.json"):
            return None, lambda: js(loglines(run, (q.get("tag") or [""])[0])), "application/json"
        if path.endswith("history.json"):
            run, since = run or (runs() or [None])[0], (q.get("since") or [""])[0]
            at = _mark(os.path.join(RUNS, *(run or "-").split("/"), "g00", "LuaUI", "Config", "live_units_hist.txt"))
            return (at, since) if at else None, lambda: js(history(run, int(since) if since.isdigit() else None)), "application/json"
        if path.endswith("data.json"):
            d, F = memo(run)
            # a run never worked out says so, and the page shows it and asks again
            if d.get("building"):
                return None, lambda: js({"error": d["building"], "building": True}), "application/json"
            return (_DRESSED.get(d.get("run")) or (None,))[-1], lambda: js(dict(d, flags=F)), "application/json"
        return None, lambda: PAGE().encode("utf-8"), "text/html; charset=utf-8"

    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        zipped = "gzip" in (self.headers.get("Accept-Encoding") or "")
        tag = ""
        try:
            mark, make, kind = self.answer(u.path, urllib.parse.parse_qs(u.query))
            if mark:   # an answer the reader already holds is not sent again (a finished game was, whole, every 5 s)
                tag = '"%s"' % hashlib.sha1(repr((u.path, u.query, mark)).encode()).hexdigest()[:20]
                if self.headers.get("If-None-Match") == tag:
                    return self.send(304, b"", kind, tag)
            hit = _SENT.get((u.path, u.query)) if tag else None
            if hit and hit[0] == tag:
                out, small = hit[1:]
            else:
                out = make()
                small = gzip.compress(out, 5) if len(out) > 2000 else None
                if tag and "since" not in u.query:
                    _SENT[u.path, u.query] = (tag, out, small)
        except Exception as e:  # a file mid-write: the page keeps its last view and asks again
            out, small, kind, tag = json.dumps({"error": repr(e)}).encode(), None, "application/json", ""
        self.send(200, small if zipped and small else out, kind, tag, zipped and bool(small))

    def send(self, code, out, kind, tag, zipped=False):
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Cache-Control", "no-cache" if tag else "no-store")
        if tag:
            self.send_header("ETag", tag)
        if zipped:
            self.send_header("Content-Encoding", "gzip")
        if code != 304:
            self.send_header("Content-Length", str(len(out)))
        self.end_headers()
        if out:
            try:
                self.wfile.write(out)
            except OSError:   # the reader went away
                pass

    def log_message(self, *a):
        pass


def main():
    global RUNS, CACHE
    ap = argparse.ArgumentParser(description="Anarva's games, live and replayed, on http://localhost:<port>")
    ap.add_argument("port", nargs="?", type=int, default=PORT, help="a second page beside the running one: 8791")
    ap.add_argument("--runs", default=RUNS, help="the folder of the games (default: this repository's runs/)")
    ap.add_argument("--cache", help="keep the worked-out views here instead of in each run's overview/ folder")
    ap.add_argument("--judge", metavar="RUN", help="judge one run's gates and print them (the server's own use)")
    a = ap.parse_args()
    RUNS, CACHE = os.path.abspath(a.runs), os.path.abspath(a.cache) if a.cache else CACHE
    os.environ.update({"ANV_RUNS": RUNS}, **({"ANV_CACHE": CACHE} if CACHE else {}))
    if a.judge:
        out = json.dumps(gate_judge(a_run(a.judge)))
        sys.stdout.reconfigure(encoding="utf-8")
        print("\nFAULTS " + out)
        return
    threading.Thread(target=warm, daemon=True).start()
    serve(a.port)


if __name__ == "__main__":
    main()

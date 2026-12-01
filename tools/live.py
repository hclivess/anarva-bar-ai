"""Live view of the game being played: http://localhost:8790 (owner, 2026-11-30: "can you do output while the games
are running? some progress report here in the window OR run a web service"; "add some charts make it nice! standard
high quality website"; "including the game (map and units etc)").

Read-only: the game and its record are never touched. Sources, per run:
  runs/<run>/g00/infolog.txt                  the harness truth lines (both teams), our checks, the army's decisions
  runs/<run>/g00/LuaUI/Config/live_map.txt     the ground, written once by the harness widget
  runs/<run>/g00/LuaUI/Config/live_units.txt   every unit where it stands, rewritten every 5 game seconds
  runs/<run>/g00/LuaUI/Config/live_series.txt  each team's economy every 5 game seconds
Serves /, /data.json and /map.json (?run=rs106; default the newest run).
  python tools/live.py
"""
import glob
import http.server
import json
import os
import re
import time
import urllib.parse

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PORT = 8790
TEAM = (r"team=(\d) units=\d+ army_m=(\d+) static_m=(\d+) m_inc=([\d.]+) e_inc=(\d+) m=(\d+)/(\d+) e=(\d+)/(\d+) "
        r"killed_m=(\d+) lost_m=(\d+)")
STAT = re.compile(r"\[HARNESS\] stats f=(\d+) dead=\w+ " + TEAM)
SER = re.compile(r"(\d+) " + TEAM)
STEP = 30 * 10  # a chart point per 10 game seconds


def runs():
    logs = glob.glob(os.path.join(ROOT, "runs", "*", "g00", "infolog.txt"))
    logs.sort(key=os.path.getmtime, reverse=True)
    return [os.path.basename(os.path.dirname(os.path.dirname(p))) for p in logs[:25]]


def mapname(run):
    """The map a run played, from the engine's own line near the top of its log ('using map "Hooked 1.1.1"')."""
    try:
        with open(os.path.join(ROOT, "runs", run, "g00", "infolog.txt"), encoding="utf-8", errors="replace") as fh:
            m = re.search(r'using map "([^"]+)"', fh.read(200000))
        return m.group(1) if m else ""
    except OSError:
        return ""


def mapfile(run):
    """The ground of the run's map: its own record, else the newest record of another game on the same map (the ground
    is a fact of the map; games before rs107 never wrote one)."""
    own = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config", "live_map.txt")
    if os.path.exists(own):
        return own
    name = mapname(run)
    if not name:
        return None
    files = glob.glob(os.path.join(ROOT, "runs", "*", "g00", "LuaUI", "Config", "live_map.txt"))
    for p in sorted(files, key=os.path.getmtime, reverse=True):
        with open(p, encoding="utf-8", errors="replace") as fh:
            if fh.readline().split(" ", 3)[-1].strip() == name:
                return p
    return None


def side(m):
    g = m.groups()
    return int(g[0]), int(g[1]), {"army": int(g[2]), "static": int(g[3]), "minc": float(g[4]), "einc": int(g[5]),
                                  "m": int(g[6]), "msto": int(g[7]), "e": int(g[8]), "esto": int(g[9]),
                                  "killed": int(g[10]), "lost": int(g[11])}


def data(run):
    names = runs()
    run = run or (names[0] if names else None)
    if run and run not in names:  # an older run asked for by name stays in the list
        names.append(run)
    log = os.path.join(ROOT, "runs", run or "-", "g00", "infolog.txt")
    if not run or not os.path.exists(log):
        return {"run": run, "runs": names, "maps": {r: mapname(r) for r in names}, "status": "no log", "pts": [], "units": []}
    with open(log, encoding="utf-8", errors="replace") as fh:
        text = fh.read()
    cfg = os.path.join(ROOT, "runs", run, "g00", "LuaUI", "Config")
    pts = {}

    def put(f, team, v):
        if f % STEP == 0:
            pts.setdefault(f, {"t": f / 30})["us" if team == 0 else "them"] = v

    for m in STAT.finditer(text):
        put(*side(m))
    ser = os.path.join(cfg, "live_series.txt")
    if os.path.exists(ser):
        with open(ser, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                m = SER.match(line)
                if m:
                    put(*side(m))
    # the army's guess of BARb's army metal, from its estimate note
    for b in re.finditer(r"f=(\d+)[^\n]*?\[inc=[^\]\n]*?budget=(\d+)", text):
        f = int(b.group(1)) // STEP * STEP
        if f in pts:
            pts[f]["guess"] = int(b.group(2))
    rows = [p for _, p in sorted(pts.items()) if "us" in p and "them" in p]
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
                    units.append([int(c[0]), c[1], c[2], int(c[3]), int(c[4]), int(c[5]), int(c[6]), int(c[7])])
    starts = {int(t): (int(x), int(z)) for t, x, z in re.findall(r"\[HARNESS\] start team=(\d) x=(\d+) z=(\d+)", text)}
    checks = re.findall(r"\[ANV-CHECK\] (t=\d+m[^\n]*)", text)[-5:]
    army = [re.sub(r"^.*?\[ANV-ARMY\] ", "", x)[:240] for x in re.findall(r"\[ANV-ARMY\][^\n]*", text)[-8:]]
    head = ""
    sw = os.path.join(ROOT, "runs", run + ".swing.txt")
    if os.path.exists(sw):
        with open(sw, encoding="utf-8", errors="replace") as fh:
            head = fh.readline().strip()
    dec = decisions(text, cfg)
    age = time.time() - os.path.getmtime(log)
    status = "finished" if ("RESULT" in text or head) else ("live" if age < 60 else "silent")
    return {"run": run, "runs": names, "status": status, "swing": head, "pts": rows, "checks": checks, "army": army,
            "units": units, "uframe": uframe, "starts": starts, "hasmap": mapfile(run) is not None,
            "map": mapname(run), "maps": {r: mapname(r) for r in names},
            **dec}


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


def decisions(text, cfg):
    """Every decision Anarva logged, as series for the page: what it built, what each lab made, what the builders
    weighed and chose, what the army did and why, where scouts went, where units fled, how long each part thought,
    and the minute-by-minute check."""
    names = {}
    p = os.path.join(cfg, "live_names.txt")
    if os.path.exists(p):
        with open(p, encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                c = ln.rstrip("\n").split("\t")
                if len(c) == 2:
                    names[c[0]] = c[1]
    built = [[int(t), u] for u, t in re.findall(r"\[ANV\] built (\S+) t=(\d+)s", text)]
    fac = [[int(f) / 30, u, r] for f, u, r in re.findall(r"\[ANV-FAC\] f=(\d+) execute (\S+) (\w+)", text)]
    army = []
    for m in re.finditer(r"\[ANV-ARMY\] f=(\d+) (\w+)( kept)? \((-?\d+),(-?\d+)\) n=(\d+)([^\n]*)", text):
        k = kv(m.group(7))
        army.append([int(m.group(1)) / 30, m.group(2), int(m.group(4)), int(m.group(5)), int(m.group(6)),
                     k.get("ours", 0), k.get("enemy", 0), k.get("budget", 0), k.get("unseen", 0)])
    # the builders' choice: each pick line lists the options with their value; the best one is what was chosen
    picks = []
    for m in re.finditer(r"\[ANV-PICK\] f=(\d+)([^\n]*)", text):
        opts = re.findall(r"\| (\w+):(\S+?)@(-?\d+),(-?\d+) v=(-?[\d.]+)", m.group(2))
        if opts:
            best = max(opts, key=lambda o: float(o[4]))
            picks.append([int(m.group(1)) / 30, best[0], best[1], float(best[4]), len(opts)])
    scouts = [[int(f) / 30, int(x), int(z)] for f, x, z in re.findall(r"\[ANV-SCOUT\] f=(\d+) send \S+ to \((-?\d+),(-?\d+)\)", text)]
    flee = [[int(f) / 30, u, int(x), int(z)] for f, u, x, z in
            re.findall(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ leave at \((-?\d+),(-?\d+)\)", text)]
    # the builders' fights back (the commander at base, rs218 on), drawn beside the leaves
    stand = [[int(f) / 30, u, int(x), int(z), int(float(hp))] for f, u, x, z, hp in
             re.findall(r"\[ANV-SAFE\] f=(\d+) (\S+) #\d+ fight at \((-?\d+),(-?\d+)\).*?hp=([\d.]+)", text)]
    think = []
    for m in re.finditer(r"\[ANV-TIME\] f=(\d+) ms per minute: ([^\n]*)", text):
        k = kv(m.group(2))
        think.append([int(m.group(1)) / 30] + [k.get(x, 0) for x in ("world", "safety", "builders", "factories", "army")])
    checks = []
    for m in re.finditer(r"\[ANV-CHECK\] t=(\d+)m ([^\n]*)", text):
        k = kv(m.group(2))
        k["t"] = int(m.group(1))
        checks.append(k)
    st = re.search(r"\[ANV-START\] box=\((-?\d+),(-?\d+)\)-\((-?\d+),(-?\d+)\) cands=(\d+) \S+ best=\((-?\d+),(-?\d+)\)", text)
    th = re.search(r"\[ANV-THEIRSTART\] box centre \((-?\d+),(-?\d+)\) assumed start \((-?\d+),(-?\d+)\)", text)
    plan = {}
    if st:
        plan["box"] = [int(st.group(i)) for i in range(1, 5)]
        plan["cands"] = int(st.group(5))
        plan["best"] = [int(st.group(6)), int(st.group(7))]
    if th:
        plan["theirs"] = [int(th.group(3)), int(th.group(4))]
    return {"names": names, "built": built, "fac": fac, "armyd": army, "picks": picks, "scouts": scouts,
            "flee": flee, "stand": stand, "think": think, "checkrows": checks, "plan": plan}


def ground(run):
    """The map's heights from the harness (once a game): size, cell, name and the grid."""
    p = mapfile(run)
    with open(p, encoding="utf-8", errors="replace") as fh:
        first = fh.readline().split(" ", 3)
        grid = [[int(float(v)) for v in ln.split()] for ln in fh if ln.strip()]
    return {"x": int(first[0]), "z": int(first[1]), "step": int(first[2]), "name": first[3].strip(), "h": grid}


def PAGE():
    """The page, read fresh each request (a file object kept open returned it once and then empty pages)."""
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "live.html"), encoding="utf-8") as fh:
        return fh.read()


class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        run = (urllib.parse.parse_qs(u.query).get("run") or [""])[0] or None
        try:
            if u.path.endswith("map.json"):
                out, kind = json.dumps(ground(run)).encode(), "application/json"
            elif u.path.endswith("data.json"):
                out, kind = json.dumps(data(run)).encode(), "application/json"
            else:
                out, kind = PAGE().encode("utf-8"), "text/html; charset=utf-8"
        except Exception as e:  # a file mid-write: the page keeps its last view and asks again
            out, kind = json.dumps({"error": repr(e)}).encode(), "application/json"
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(out)

    def log_message(self, *a):
        pass


if __name__ == "__main__":
    http.server.ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()

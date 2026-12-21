"""Every frame of chosen units in one of our games, from its demo played headless: the yardstick for the world model.

usage: python -I tools/trace_replay.py <run> --from F --to F (--uid 11228 | --unit 1:corcom[:n]) [--out runs/<run>/trace]

The deep capture samples units once a second (`d_pos`), too coarse to tell which frame a unit turned, slowed or
stopped: v1a78's Cortex commander lost 2 elmos to memory between two samples (f=390-420) and that alone put it on the
Solar's site later (issue 156 point 3). This plays the game's own demo on its own engine, skips to `--from` and prints
for each unit, after each frame's sim (`GameFramePost`, so line f is what frame f left, as world_check's tracks are):

    [TRACE] f uid x y z heading vx vz speed | cmd goal(x,z) goalRadius cwp(x,z) nwp(x,z) wanted current state

`speed` is the engine's |velocity| per frame; the part after `|` is the engine's own move state
(`Spring.GetUnitMoveTypeData`): where it is going, the waypoint it steers at, the speed it wants and has.
Lines go to <out>/LuaUI/Config/trace.txt. `--unit team:def[:n]` takes the n-th (from 1) unit of that kind the team got, by
`runs/replays_deep.db`.
"""
import argparse
import glob
import os
import shutil
import sqlite3
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from run_replay import BAR_DATA, engine_for  # noqa: E402

WIDGET = r'''
function widget:GetInfo()
	return { name = "Trace", desc = "dev: every frame of chosen units", author = "anarva-dev", layer = 0, enabled = true }
end
local UIDS = { %(uids)s }
local FROM, TO = %(lo)d, %(hi)d
local out
function widget:Initialize()
	Spring.SendCommands("specfullview 1")
	out = io.open("LuaUI/Config/trace.txt", "w")  -- user widgets write only under LuaUI/Config
end
function widget:GameFrame(n)
	-- the demo plays at real speed; skip simulates at full speed and the callins still run (zz_replay_analyzer.lua)
	if n == 1 then Spring.SendCommands("skip f" .. (TO + 2)) end
	if n > TO + 1 then
		if out then out:close(); out = nil end
		Spring.SendCommands("quitforce")
	end
end
local function n2(v) return v and string.format("%%.2f", v) or "-" end
function widget:GameFramePost(n)
	if n < FROM or n > TO or not out then return end
	for _, u in ipairs(UIDS) do
		local x, y, z = Spring.GetUnitPosition(u)
		if x then
			local vx, _, vz, sp = Spring.GetUnitVelocity(u)
			local h = Spring.GetUnitHeading(u) or 0
			local q = Spring.GetUnitCommands(u, 1)
			local c = (q and q[1]) and q[1].id or 0
			local m = Spring.GetUnitMoveTypeData(u) or {}
			out:write(string.format("[TRACE] %%d %%d %%.3f %%.2f %%.3f %%d %%.4f %%.4f %%.4f | %%d %%s,%%s %%s %%s,%%s %%s,%%s %%s %%s %%s\n",
				n, u, x, y, z, h, vx, vz, sp or 0, c, n2(m.goalx), n2(m.goalz), n2(m.goalRadius),
				n2(m.currwaypointx), n2(m.currwaypointz), n2(m.nextwaypointx), n2(m.nextwaypointz),
				n2(m.wantedSpeed), n2(m.currentSpeed), tostring(m.progressState)))
		end
	end
end
'''


def uid_of(run, spec):
    """team:def[:n] -> the engine id of the n-th such unit the team got (by birth)"""
    team, name, *n = spec.split(":")
    db = sqlite3.connect(f"file:{os.path.join(HERE, '..', 'runs', 'replays_deep.db')}?mode=ro", uri=True)
    rows = db.execute("select uid from d_unit where replay_id=? and team=? and def=? order by born_f, u",
                      (f"ours-{run}", int(team), name)).fetchall()
    k = int(n[0]) if n else 1
    if len(rows) < k:
        sys.exit(f"no {spec} in ours-{run}")
    return rows[k - 1][0]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--from", dest="lo", type=int, required=True)
    ap.add_argument("--to", dest="hi", type=int, required=True)
    ap.add_argument("--uid", type=int, action="append", default=[])
    ap.add_argument("--unit", action="append", default=[])
    ap.add_argument("--out")
    ap.add_argument("--minutes", type=float, default=20.0)
    a = ap.parse_args()
    uids = a.uid + [uid_of(a.run, s) for s in a.unit]
    if not uids:
        sys.exit("name a unit: --uid or --unit")
    demo = (glob.glob(os.path.join(HERE, "..", "runs", a.run, "g00", "demos", "*.sdfz")) or [None])[0]
    engine = demo and engine_for(demo)
    if not engine:
        sys.exit(f"no demo or engine for {a.run}")
    out = os.path.abspath(a.out or os.path.join(HERE, "..", "runs", a.run, "trace"))
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(os.path.join(out, "LuaUI", "Widgets"))
    open(os.path.join(out, "LuaUI", "Widgets", "zz_trace.lua"), "w").write(
        WIDGET % {"uids": ", ".join(map(str, uids)), "lo": a.lo, "hi": a.hi})
    port = 20000 + (abs(hash(demo)) % 20000)
    open(os.path.join(out, "springsettings.cfg"), "w").write(f"HostPortDefault = {port}\nHostPort = {port}\nHangTimeout = 0\n")
    env = dict(os.environ, SPRING_DATADIR=BAR_DATA)
    with open(os.path.join(out, "stdout.txt"), "w") as log:
        p = subprocess.Popen([engine, "--write-dir", out, os.path.abspath(demo)], env=env, stdout=log,
                             stderr=subprocess.STDOUT, cwd=out)
        try:
            p.wait(timeout=a.minutes * 60)
        except subprocess.TimeoutExpired:
            p.kill()
    t = os.path.join(out, "LuaUI", "Config", "trace.txt")
    if not os.path.exists(t) or os.path.getsize(t) == 0:
        sys.exit(f"no trace: see {os.path.join(out, 'stdout.txt')}")
    sys.stdout.write(open(t).read())


if __name__ == "__main__":
    main()

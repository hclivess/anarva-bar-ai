#!/usr/bin/env python3
"""
Animated GIF of one replay from the analyzer's deep capture: every unit and building of both teams on the map, second
by second, with the clock, the metal income and the army growing alongside. Real data only: d_pos (every unit every
second), d_unit (type, team, death place), d_res (economy every second), d_terrain / d_spot (ground and metal spots)
from runs/replays_deep.db; the map and the winner from runs/replays.db.

    python tools/make_replay_gif.py [--id 6241036b] [--out docs/replay_analyzer.gif] [--step 5] [--fps 8] [--dpi 80]

--id may be the first characters of a replay id (`python tools/replay_view.py list` shows the replays with deep data).
    python tools/make_replay_gif.py --run v1a161 --out docs/our_game.gif --step 20 --fps 6 --dpi 62

--run draws one of our games (any number of teams a side) from its own recording, over the picture of its map: nothing is
played back. It can't tell what each side saw, and marks deaths only for games that have live_track.txt (v1a163 on).
Needs matplotlib, pillow and numpy. Plays nothing: it only reads the databases.
Palette: the dataviz reference instance, dark surface (categorical slots 1 and 2).
"""
import argparse
import os
import sqlite3

import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.animation import FuncAnimation, PillowWriter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUNS = os.environ.get("ANV_RUNS") or os.path.join(ROOT, "runs")  # another tree's runs: ANV_RUNS=<path>
DB = os.path.join(RUNS, "replays.db")
DEEP = os.path.join(RUNS, "replays_deep.db")
FPS_GAME = 30  # game frames per second (engine fact)

SURFACE = "#191919"
INK = "#efefef"
INK2 = "#9c9c9c"
GRID = "#333333"
WIN = "#338ced"   # slot 1, dark step
LOSE = "#e76624"  # slot 2, dark step


def ro(path):
    return sqlite3.connect(f"file:{path}?mode=ro", uri=True)


def load(rid_prefix):
    d = ro(DEEP)
    d.execute(f"attach '{'file:' + DB + '?mode=ro'}' as r")
    rid = d.execute("select replay_id from d_meta where replay_id like ? and status='done'",
                    (rid_prefix + "%",)).fetchone()
    if not rid:
        raise SystemExit(f"no deep capture for {rid_prefix}")
    rid = rid[0]
    mp = d.execute("select name, size_x, size_z from d_map where replay_id=?", (rid,)).fetchone()
    teams = {t: (name, won) for t, name, won in
             d.execute("select team, name, won from r.teams where replay_id=?", (rid,))}
    fmt = d.execute("select format from r.replays where id=?", (rid,)).fetchone()
    # the sides are the commanders' teams and are told by their faction: no player's name goes into a picture
    com = d.execute("select team, def, died_f from d_unit where replay_id=? and (def like '%com' or def like '%comlvl%')",
                    (rid,)).fetchall()
    fac = {"arm": "Armada", "cor": "Cortex", "leg": "Legion"}
    if teams:
        side = {t: fac.get(df[:3], df) for t, df, _ in com}
        same = len(set(side.values())) < len(side)
        teams = {t: (side.get(t, "?") + (f" {k + 1}" if same else ""), teams[t][1]) for k, t in enumerate(sorted(teams))}
    else:
        # one of our games (`game_view.py capture`, id ours-<run>): it is in no replay library. The side whose
        # commander stands at the end won
        teams = {t: (f"{'Anarvā' if t == 0 else 'BARb hard aggressive'} ({fac.get(df[:3], df)})", died is None)
                 for t, df, died in com}
        fmt = ("1v1 against BARb",)
    # ground: the first height grid
    ter = d.execute("select cols, rows, heights from d_terrain where replay_id=? order by f limit 1", (rid,)).fetchone()
    hgt = None
    if ter:
        cols, rows, hs = ter
        hgt = np.array([float(v) for v in hs.split(",")[:cols * rows]]).reshape(rows, cols)
    spots = np.array(d.execute("select x, z from d_spot where replay_id=?", (rid,)).fetchall() or [(0, 0)])
    units = {u: (df, team, died, dx, dz) for u, df, team, died, dx, dz in
             d.execute("select u, def, team, died_f, dx, dz from d_unit where replay_id=?", (rid,))}
    facts = {n: (cm or 0, a, s, b) for n, cm, a, s, b in
             d.execute("select name, cost_m, armed, static, builder from unitdefs")}
    pos = {}
    for f, u, x, z, build, los in d.execute("select f, u, x, z, build, los from d_pos where replay_id=? order by f", (rid,)):
        pos.setdefault(f, []).append((u, x, z, build, los or 0))
    res = {}
    for f, team, m_inc in d.execute("select f, team, m_inc from d_res where replay_id=? order by f", (rid,)):
        res.setdefault(team, []).append((f / FPS_GAME, m_inc))
    return dict(rid=rid, map=mp, teams=teams, fmt=fmt[0] if fmt else "?", hgt=hgt, spots=spots,
                units=units, facts=facts, pos=pos, res=res)


def load_run(run):
    """One of our games in the shape load() gives, the four teams of a side as one, from the recorder's own files"""
    import subprocess
    import sys
    import tempfile
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import live
    import watch
    frames, snaps, ground, name = watch.read(run)
    names = {"arm": "Armada", "cor": "Cortex", "leg": "Legion"}
    fac, size, facts, res = {}, {}, {}, {}
    for ours, team, kind, *_ in snaps[0]:
        if is_comm(kind):
            fac[0 if ours else 1] = names.get(kind[:3], kind)
            size.setdefault(0 if ours else 1, set()).add(team)
    # their commanders that stand at the end tell who won (a whole side falls with its last one)
    left = {0 if o else 1 for o, _, kind, *_ in snaps[-1] if is_comm(kind)}
    teams = {0: (f"Anarvā ({fac[0]})", 0 in left), 1: (f"BARb hard aggressive ({fac[1]})", 0 not in left)}
    cost = {n: c["cost"] for n, c in live.deffacts().items()}
    units, pos = {}, {}
    for f, snap in zip(frames, snaps):
        for ours, team, kind, flags, x, z, hp, built in snap:
            side = 0 if ours else 1
            units[(side, kind)] = (kind, side, None, None, None)
            facts[kind] = (cost.get(kind, 0), flags & 2, not flags & 1, flags & 8)  # flags: 1 moves, 2 armed, 8 builder
            pos.setdefault(f, []).append(((side, kind), x, z, built / 100, 0))
    seen = watch.track(run)
    for d in seen[1] if seen else []:
        units[("died", d[1], d[0])] = (d[4], 0 if d[2] else 1, d[0], d[5], d[6])
    mine = {t for t, v in live.setup(run).items() if v.get("ally", 0) == 0}
    with open(os.path.join(live.game(run).cfg, "live_series.txt"), encoding="utf-8", errors="replace") as fh:
        for ln in fh:
            c = ln.split()
            v = dict(p.split("=", 1) for p in c[1:] if "=" in p)
            if "m_inc" in v:
                by = res.setdefault(0 if int(v["team"]) in mine else 1, {})
                by[int(c[0]) / FPS_GAME] = by.get(int(c[0]) / FPS_GAME, 0) + float(v["m_inc"])
    with tempfile.TemporaryDirectory() as tmp:
        out = os.path.join(tmp, "map.png")
        subprocess.run([sys.executable, "-P", os.path.join(ROOT, "tools", "map_picture.py"), name, out], check=True)
        picture = plt.imread(out)
    n = max(len(s) for s in size.values())
    return dict(rid="ours-" + run, map=(name, ground[0], ground[1]), teams=teams, fmt=f"{n}v{n} against BARb", hgt=None,
                picture=picture, spots=np.empty((0, 2)), units=units, facts=facts, pos=pos, deaths=bool(seen),
                res={s: sorted(by.items()) for s, by in res.items()})


def is_comm(name):
    return name.endswith("com") or "comlvl" in name


def army_by_second(g):
    """Metal of each team's finished, armed, mobile units (commander apart), every captured second."""
    out = {t: [] for t in g["teams"]}
    for f in sorted(g["pos"]):
        tot = {t: 0.0 for t in g["teams"]}
        for u, x, z, build, _ in g["pos"][f]:
            df, team, *_ = g["units"].get(u, (None, None))
            fa = g["facts"].get(df)
            if fa is None or team not in tot or build < 1 or is_comm(df):
                continue
            cm, armed, static, _ = fa
            if armed and not static:
                tot[team] += cm
        for t in tot:
            out[t].append((f / FPS_GAME, tot[t]))
    return out


def smooth(series, window_s):
    """Trailing mean over window_s seconds (the per-second income jumps with every reclaim and wind gust)."""
    t = np.array([s[0] for s in series])
    v = np.array([s[1] for s in series])
    out = np.empty_like(v)
    for i in range(len(v)):
        out[i] = v[(t > t[i] - window_s) & (t <= t[i])].mean()
    return t, out


def slim(path, fps):
    """The GIF saved again with one palette and only the pixels that changed in each frame: the map's picture is stored once"""
    from PIL import Image
    im, frames = Image.open(path), []
    for i in range(im.n_frames):
        im.seek(i)
        frames.append(im.convert("RGB"))
    pal = frames[len(frames) * 3 // 4].quantize(colors=128, dither=Image.Dither.NONE)
    idx = [np.array(f.quantize(palette=pal, dither=Image.Dither.NONE)) for f in frames]
    out = []
    for i, now in enumerate(idx):
        p = Image.fromarray(now if i == 0 else np.where(now == idx[i - 1], 255, now).astype(np.uint8), "P")
        p.putpalette((pal.getpalette() + [0] * 768)[:768])
        out.append(p)
    # a frame equal to the one before is joined to it by the writer, which adds their times up
    out[0].save(path, save_all=True, append_images=out[1:], duration=1000 // fps, loop=0, transparency=255, disposal=1,
                optimize=False)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--id", default="6241036b")
    ap.add_argument("--run", help="one of our games, drawn from its own recording")
    ap.add_argument("--out", default=os.path.join(ROOT, "docs", "replay_analyzer.gif"))
    ap.add_argument("--step", type=int, default=5, help="game seconds per GIF frame")
    ap.add_argument("--fps", type=int, default=8)
    ap.add_argument("--dpi", type=int, default=80)
    ap.add_argument("--sight", type=int, default=-1,
                    help="ally team whose sight to show (enemy units out of its sight drawn faint, radar blips hollow); "
                         "default 0 for our games (ours-<run>), none for library replays")
    a = ap.parse_args()

    g = load_run(a.run) if a.run else load(a.id)
    sight = a.sight if a.sight >= 0 else (0 if g["rid"].startswith("ours-") and not a.run else -1)
    name, sx, sz = g["map"]
    # the winner first and blue; in our own recorded games we are, won or lost
    order = sorted(g["teams"]) if a.run else sorted(g["teams"], key=lambda t: -g["teams"][t][1])
    col = dict(zip(order, (WIN, LOSE)))
    lab = {t: f"{g['teams'][t][0]} ({'winner' if g['teams'][t][1] else 'loser'})" for t in order}
    army = army_by_second(g)
    inc = {t: smooth(g["res"].get(t, [(0, 0)]), 10) for t in order}
    arm = {t: (np.array([s[0] for s in army[t]]), np.array([s[1] for s in army[t]])) for t in order}
    frames = sorted(g["pos"])
    frames = frames[::a.step] + ([frames[-1]] if frames[-1] not in frames[::a.step] else [])
    t_end = frames[-1] / FPS_GAME / 60

    plt.rcParams.update({"font.family": "DejaVu Sans", "font.size": 10, "text.color": INK,
                         "axes.labelcolor": INK2, "xtick.color": INK2, "ytick.color": INK2,
                         "axes.edgecolor": GRID})
    fig = plt.figure(figsize=(12, 6.75), facecolor=SURFACE)
    gs = fig.add_gridspec(2, 2, width_ratios=[1.05, 1], left=0.04, right=0.93, top=0.86, bottom=0.13,
                          wspace=0.12, hspace=0.38)
    axm = fig.add_subplot(gs[:, 0])
    axi = fig.add_subplot(gs[0, 1])
    axa = fig.add_subplot(gs[1, 1])
    for ax in (axm, axi, axa):
        ax.set_facecolor(SURFACE)

    fig.text(0.04, 0.95, f"{name} · {g['fmt']} · {('game ' + g['rid'][5:]) if g['rid'].startswith('ours-') else 'replay ' + g['rid'][:8]}", fontsize=15, fontweight="bold", color=INK)
    fig.text(0.04, 0.905, ("Our game from its deep capture: enemy units faint where we had no sight of them, hollow where "
                           "only radar saw them (d_pos.los)") if sight >= 0 else
             "Every unit and building of both sides, as recorded while the game was played" if a.run else
             "Every unit and building of both teams, every second, from the replay analyzer's deep capture "
             "(runs/replays_deep.db: d_pos, d_unit, d_res)", fontsize=10, color=INK2)

    # map: ground as grey shading, metal spots as rings
    if g["hgt"] is not None:
        axm.imshow(g["hgt"], cmap="gray", extent=(0, sx, sz, 0), alpha=0.45, interpolation="bilinear", zorder=0)
    if g.get("picture") is not None:  # a little dark, so the units stand out
        axm.imshow(g["picture"], extent=(0, sx, sz, 0), alpha=0.6, interpolation="bilinear", zorder=0)
    axm.scatter(g["spots"][:, 0], g["spots"][:, 1], s=26, facecolors="none", edgecolors="#8a8a8a",
                linewidths=0.8, zorder=1)
    axm.set_xlim(0, sx)
    axm.set_ylim(sz, 0)
    axm.set_aspect("equal")
    axm.set_xticks([0, sx // 2, sx])
    axm.set_yticks([0, sz // 2, sz])
    axm.tick_params(labelsize=8)
    for s in axm.spines.values():
        s.set_color(GRID)
    clock = axm.text(0.02, 0.97, "", transform=axm.transAxes, fontsize=18, fontweight="bold", va="top", color=INK,
                     bbox=dict(boxstyle="round,pad=0.25", fc=SURFACE, ec=GRID, alpha=0.85), zorder=6)
    counts = axm.text(0.02, 0.03, "", transform=axm.transAxes, fontsize=9, va="bottom", color=INK,
                      bbox=dict(boxstyle="round,pad=0.3", fc=SURFACE, ec=GRID, alpha=0.85), zorder=6)
    # legend for marks (shape carries kind; colour carries team; names in the side panels)
    from matplotlib.lines import Line2D
    handles = [Line2D([], [], ls="", marker="o", ms=5, mfc=INK2, mec=SURFACE, label="unit"),
               Line2D([], [], ls="", marker="s", ms=5, mfc=INK2, mec=SURFACE, label="building"),
               Line2D([], [], ls="", marker="*", ms=11, mfc=INK2, mec=INK, label="commander"),
               Line2D([], [], ls="", marker="o", ms=5, mfc="none", mec="#8a8a8a", label="metal spot"),
               Line2D([], [], ls="", marker="x", ms=6, mec=INK, label="died (last step)")]
    if a.run:  # the recording names no metal spots, and an older one no deaths
        handles = [h for h in handles if h.get_label() != "metal spot" and (g["deaths"] or "died" not in h.get_label())]
    if sight >= 0:
        handles += [Line2D([], [], ls="", marker="o", ms=5, mfc="none", mec=INK2, label="enemy on radar only"),
                    Line2D([], [], ls="", marker="o", ms=5, mfc=INK2, mec=SURFACE, alpha=0.3, label="enemy unseen")]
    leg = axm.legend(handles=handles, loc="lower right", fontsize=8, facecolor=SURFACE, edgecolor=GRID,
                     labelcolor=INK, framealpha=0.85)
    leg.set_zorder(6)

    layers = {}
    for t in order:
        layers[t] = dict(
            mob=axm.scatter([], [], s=14, c=col[t], edgecolors=SURFACE, linewidths=0.5, zorder=3),
            bld=axm.scatter([], [], s=18, marker="s", c=col[t], edgecolors=SURFACE, linewidths=0.5, zorder=2),
            wip=axm.scatter([], [], s=18, marker="s", facecolors="none", edgecolors=col[t], linewidths=0.8, zorder=2),
            com=axm.scatter([], [], s=320, marker="*", c=col[t], edgecolors=INK, linewidths=1.0, zorder=5),
            rad=axm.scatter([], [], s=16, facecolors="none", edgecolors=col[t], linewidths=0.9, zorder=3),
            hid=axm.scatter([], [], s=14, c=col[t], edgecolors="none", alpha=0.28, zorder=2))
    dead = axm.scatter([], [], s=22, marker="x", c=INK, linewidths=1.0, zorder=4)

    def panel(ax, title, ylabel, data):
        ax.set_title(title, loc="left", fontsize=11, color=INK, pad=6)
        ax.set_xlim(0, t_end)
        ymax = max(float(np.max(v)) for _, v in data.values()) * 1.12
        ax.set_ylim(0, ymax)
        ax.set_ylabel(ylabel, fontsize=9)
        ax.set_xlabel("game minute", fontsize=9)
        ax.grid(axis="y", color=GRID, lw=0.6)
        for s in ("top", "right"):
            ax.spines[s].set_visible(False)
        lines = {t: ax.plot([], [], color=col[t], lw=2, solid_capstyle="round")[0] for t in order}
        tips = {t: ax.text(0, 0, "", fontsize=9, color=INK, va="center") for t in order}
        dots = {t: ax.plot([], [], "o", ms=6, color=col[t], mec=SURFACE, mew=1.5)[0] for t in order}
        return lines, tips, dots

    pi = panel(axi, "Metal income (10 s trailing mean)", "metal / s", inc)
    pa = panel(axa, "Army: metal in armed mobile units (commander apart)", "metal", arm)
    leg2 = axi.legend([pi[0][t] for t in order], [lab[t] for t in order], loc="upper left", fontsize=9,
                      facecolor=SURFACE, edgecolor=GRID, labelcolor=INK, framealpha=0.9)
    fig.text(0.04, 0.025, f"Source: our game runs/{a.run}, its own recording, drawn by tools/make_replay_gif.py" if a.run else (f"Source: our game runs/{g['rid'][5:]} (demo captured by tools/game_view.py capture); data read from "
              if g['rid'].startswith('ours-') else f"Source: replay {g['rid']} ({name}), played back headless once; data read from ")
             + "runs/replays_deep.db and runs/replays.db by tools/make_replay_gif.py", fontsize=8, color=INK2)

    def update(i):
        f = frames[i]
        tmin = f / FPS_GAME / 60
        clock.set_text(f"{int(f / FPS_GAME) // 60}:{int(f / FPS_GAME) % 60:02d}")
        cnt = {t: [0, 0] for t in order}
        pts = {t: dict(mob=[], bld=[], wip=[], com=[], rad=[], hid=[]) for t in order}
        for u, x, z, build, los in g["pos"][f]:
            df, team, *_ = g["units"].get(u, (None, None))
            if team not in pts:
                continue
            fa = g["facts"].get(df, (0, 0, 0, 0))
            if is_comm(df or ""):
                k = "com"
            elif fa[2]:
                k = "bld" if build >= 1 else "wip"
                cnt[team][1] += 1
            else:
                k = "mob"
                cnt[team][0] += 1
            if sight >= 0 and team != sight and k != "com":
                seen, radar = (los >> (2 * sight)) & 1, (los >> (2 * sight)) & 2
                if not seen:
                    k = "rad" if radar else "hid"
            pts[team][k].append((x, z))
        for t in order:
            for k, sc in layers[t].items():
                sc.set_offsets(np.array(pts[t][k]) if pts[t][k] else np.empty((0, 2)))
        lo = frames[i - 1] if i else 0
        dd = [(dx, dz) for (df, team, died, dx, dz) in g["units"].values()
              if died is not None and lo < died <= f and dx is not None]
        dead.set_offsets(np.array(dd) if dd else np.empty((0, 2)))
        counts.set_text("\n".join(f"{g['teams'][t][0].split(' (')[0].split(' hard')[0]}: {cnt[t][0]} units, {cnt[t][1]} buildings" for t in order))
        for (lines, tips, dots), data, fmtv in ((pi, inc, "{:.0f}/s"), (pa, arm, "{:,.0f}")):
            for t in order:
                tt, vv = data[t]
                m = tt <= f / FPS_GAME
                x, y = tt[m] / 60, vv[m]
                lines[t].set_data(x, y)
                if len(x):
                    dots[t].set_data([x[-1]], [y[-1]])
                    tips[t].set_position((x[-1] + t_end * 0.015, y[-1]))
                    tips[t].set_text(fmtv.format(y[-1]))
            # two labels nearer than a line of text are set apart, the higher value above
            ax, two = tips[order[0]].axes, sorted(order, key=lambda t: tips[t].get_position()[1])
            line = ax.get_ylim()[1] * 0.09
            for lo_t, hi_t in zip(two, two[1:]):
                (xl, yl), (xh, yh) = tips[lo_t].get_position(), tips[hi_t].get_position()
                if yh - yl < line:
                    tips[lo_t].set_position((xl, (yl + yh - line) / 2))
                    tips[hi_t].set_position((xh, (yl + yh + line) / 2))
        return []

    n_hold = a.fps * 2  # hold the last frame two seconds
    seq = list(range(len(frames))) + [len(frames) - 1] * n_hold
    anim = FuncAnimation(fig, lambda k: update(seq[k]), frames=len(seq), blit=False)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    anim.save(a.out, writer=PillowWriter(fps=a.fps), dpi=a.dpi, savefig_kwargs={"facecolor": SURFACE})
    slim(a.out, a.fps)
    print(f"{a.out}: {len(seq)} frames, {len(seq) / a.fps:.1f} s, {os.path.getsize(a.out) / 1e6:.2f} MB")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""
Animated GIF of the economy simulator (core-rs/src/brain/sim.rs) against one of our games: at each `[ANV-SIM]` state the
game logged (every 5 game seconds), the 30 s the model played forward, set against the metal and energy stores the
harness sampled in the same seconds. The forecasts come from `sim_check --paths`, which runs the AI's own code on the
logged states; nothing is re-implemented here.

    cd core-rs && cargo run --release --example sim_check -- ../runs/rs124/g00 30 --paths ../runs/rs124/sim_paths.csv
    python tools/make_sim_gif.py --run rs124 [--out docs/simulator.gif] [--every 2]

Plays nothing: it reads the run's log, the harness series and the CSV.
"""
import argparse
import csv
import os
import re
from collections import defaultdict

import numpy as np
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.animation import FuncAnimation, PillowWriter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUNS = os.environ.get("ANV_RUNS") or os.path.join(ROOT, "runs")  # another tree's runs: ANV_RUNS=<path>
FPS_GAME = 30  # game frames per second (engine fact)

SURFACE = "#191919"
INK = "#efefef"
INK2 = "#9c9c9c"
GRID = "#333333"
TRUE = "#338ced"  # slot 1, dark step: what happened
SIM = "#e76624"   # slot 2, dark step: what the model said


def truth(run):
    """frame -> (metal, metal store, energy, energy store) of team 0, from the harness's samples"""
    g = os.path.join(RUNS, run, "g00")
    lines = []
    ser = os.path.join(g, "LuaUI", "Config", "live_series.txt")
    if os.path.exists(ser):
        lines += open(ser, encoding="utf-8", errors="replace").read().splitlines()
    for l in open(os.path.join(g, "infolog.txt"), encoding="utf-8", errors="replace"):
        if "[HARNESS] stats f=" in l:
            lines.append(l.split("[HARNESS] stats f=")[1])
    out = {}
    for l in lines:
        if "team=0" not in l:
            continue
        f = re.match(r"\s*(\d+)", l)
        m = re.search(r"\bm=([\d.]+)/([\d.]+)", l)
        e = re.search(r"\be=([\d.]+)/([\d.]+)", l)
        if f and m and e:
            out[int(f.group(1))] = (float(m.group(1)), float(m.group(2)), float(e.group(1)), float(e.group(2)))
    return dict(sorted(out.items()))


def forecasts(path):
    """state frame -> [(sec, metal, energy)]"""
    fc = defaultdict(list)
    with open(path, newline="") as fh:
        for r in csv.DictReader(fh):
            fc[int(r["f"])].append((int(r["sec"]), float(r["m"]), float(r["e"])))
    return dict(sorted(fc.items()))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", default="rs124")
    ap.add_argument("--paths", default="", help="sim_check --paths CSV (default runs/<run>/sim_paths.csv)")
    ap.add_argument("--out", default=os.path.join(ROOT, "docs", "simulator.gif"))
    ap.add_argument("--every", type=int, default=2, help="logged states per GIF frame")
    ap.add_argument("--fps", type=int, default=6)
    ap.add_argument("--dpi", type=int, default=80)
    ap.add_argument("--window", type=float, default=4.0, help="game minutes shown, the last one ahead of the clock")
    a = ap.parse_args()

    tr = truth(a.run)
    fc = forecasts(a.paths or os.path.join(RUNS, a.run, "sim_paths.csv"))
    tf = np.array(list(tr))
    tv = np.array(list(tr.values()))
    tmin = tf / FPS_GAME / 60
    states = [f for f in fc if f + 30 * FPS_GAME <= tf[-1]]
    frames = states[::a.every]

    # the error 30 s on, state by state, as sim_check reports it
    def at(f):
        i = np.searchsorted(tf, f)
        return tv[min(i, len(tv) - 1)]
    err = {f: (abs(fc[f][-1][1] - at(f + fc[f][-1][0] * FPS_GAME)[0]), abs(fc[f][-1][2] - at(f + fc[f][-1][0] * FPS_GAME)[2]))
           for f in states}

    plt.rcParams.update({"font.family": "DejaVu Sans", "font.size": 10, "text.color": INK,
                         "axes.labelcolor": INK2, "xtick.color": INK2, "ytick.color": INK2, "axes.edgecolor": GRID})
    fig = plt.figure(figsize=(12, 6.75), facecolor=SURFACE)
    gs = fig.add_gridspec(2, 1, left=0.07, right=0.97, top=0.80, bottom=0.12, hspace=0.42)
    axm, axe = fig.add_subplot(gs[0]), fig.add_subplot(gs[1])
    fig.text(0.07, 0.94, f"The economy simulator against game {a.run}", fontsize=15, fontweight="bold", color=INK)
    fig.text(0.07, 0.895, "Every 5 game seconds the AI plays its economy 30 s forward (core-rs/src/brain/sim.rs); "
             "orange is that forecast, blue what the stores did", fontsize=10, color=INK2)
    t_end = tmin[-1]

    def panel(ax, title, k, sto):
        ax.set_facecolor(SURFACE)
        ax.set_title(title, loc="left", fontsize=11, color=INK, pad=6)
        ax.set_xlim(0, t_end)
        ax.set_ylim(0, float(np.max(tv[:, sto])) * 1.08)
        ax.set_xlabel("game minute", fontsize=9)
        ax.grid(axis="y", color=GRID, lw=0.6)
        for s in ("top", "right"):
            ax.spines[s].set_visible(False)
        ax.plot(tmin, tv[:, sto], color=INK2, lw=1, ls=":", label="store capacity")
        ghosts = [ax.plot([], [], color=SIM, lw=1, alpha=0.18)[0] for _ in range(6)]
        real, = ax.plot([], [], color=TRUE, lw=2, solid_capstyle="round", label="what was in store")
        fut, = ax.plot([], [], color=SIM, lw=2, solid_capstyle="round", label="the forecast, 30 s ahead")
        now, = ax.plot([], [], "o", ms=7, color=TRUE, mec=SURFACE, mew=1.5)
        tip = ax.text(0, 0, "", fontsize=9, color=INK, va="center")
        return dict(ax=ax, k=k, real=real, fut=fut, now=now, tip=tip, ghosts=ghosts)

    pm = panel(axm, "Metal in store", 0, 1)
    pe = panel(axe, "Energy in store", 2, 3)
    axm.legend(loc="upper left", fontsize=9, facecolor=SURFACE, edgecolor=GRID, labelcolor=INK, framealpha=0.9)
    clock = fig.text(0.97, 0.94, "", fontsize=18, fontweight="bold", color=INK, ha="right")
    score = fig.text(0.07, 0.86, "", fontsize=10, color=INK)
    fig.text(0.07, 0.025, f"Source: runs/{a.run}/g00 (infolog [ANV-SIM] states, harness live_series); forecasts by "
             "core-rs/examples/sim_check.rs --paths; drawn by tools/make_sim_gif.py", fontsize=8, color=INK2)

    def draw(i):
        f = frames[i]
        upto = tf <= f
        t0 = f / FPS_GAME / 60
        past = [s for s in frames[:i + 1]][-7:-1]
        for p, unit in ((pm, 0), (pe, 1)):
            k = p["k"]
            p["real"].set_data(tmin[upto], tv[upto, k])
            path = fc[f]
            xs = [t0] + [t0 + s / 60 for s, _, _ in path]
            ys = [at(f)[k]] + [(m, e)[unit] for _, m, e in path]
            p["fut"].set_data(xs, ys)
            p["now"].set_data([t0], [at(f)[k]])
            p["tip"].set_position((xs[-1] + a.window * 0.01, ys[-1]))
            p["tip"].set_text(f"{ys[-1]:.0f} forecast\n{at(f + path[-1][0] * FPS_GAME)[k]:.0f} true")
            for g_line, q in zip(p["ghosts"], past):
                q0 = q / FPS_GAME / 60
                g_line.set_data([q0] + [q0 + s / 60 for s, _, _ in fc[q]], [at(q)[k]] + [(m, e)[unit] for _, m, e in fc[q]])
            lo = max(0.0, t0 + 1.0 - a.window)
            p["ax"].set_xlim(lo, lo + a.window)
        clock.set_text(f"{int(t0)}:{int(t0 * 60) % 60:02d}")
        done = [err[s] for s in states if s <= f]
        em, ee = np.mean([d[0] for d in done]), np.mean([d[1] for d in done])
        score.set_text(f"mean error 30 s on, so far: metal {em:.0f}, energy {ee:.0f} ({len(done)} forecasts)")
        return []

    anim = FuncAnimation(fig, draw, frames=len(frames), blit=False)
    anim.save(a.out, writer=PillowWriter(fps=a.fps), dpi=a.dpi, savefig_kwargs={"facecolor": SURFACE})
    allm = np.mean([v[0] for v in err.values()])
    alle = np.mean([v[1] for v in err.values()])
    print(f"{a.out}: {len(frames)} frames, {len(states)} forecasts; mean error metal {allm:.0f}, energy {alle:.0f}")


if __name__ == "__main__":
    main()

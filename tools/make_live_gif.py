#!/usr/bin/env python3
"""
Animated GIF of the live page (tools/live.py) for the README: one full-page screenshot taken by a headless Chromium
(Edge or Chrome, in a throwaway profile so the owner's browser is untouched), then a camera that pans down through the
page and rests on each section: who is ahead, the battlefield, the largest problems, what decided the game and the game
over time, then the titles of the sections behind it.

    python tools/live.py &                       # the page must be served
    python tools/make_live_gif.py --run v1a174 --film 20 --out docs/our_game.gif
    python tools/make_live_gif.py [--run rs107] [--out docs/live_page.gif] [--theme dark] [--width 1400] [--gif-width 960]

--film N photographs the page's battlefield, legend and figures every N game seconds instead: a whole game from above, in
the page's own marks. Owner, 2026-12-27: "did you have a separate system for the gif? the legend on the page is already
proper".

Plays nothing: it only reads the page.
"""
import argparse
import os
import shutil
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BROWSERS = [
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    os.path.expandvars(r"%LOCALAPPDATA%\Google\Chrome\Application\chrome.exe"),
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
]


def shoot(url, width, height, out):
    exe = next((b for b in BROWSERS if os.path.exists(b)), None) or shutil.which("chromium") or shutil.which("chrome")
    if not exe:
        raise SystemExit("no Chrome or Edge found")
    prof = tempfile.mkdtemp(prefix="livegif_")
    try:
        # virtual time lets the page fetch its data and draw before the shot (it refreshes every 5 s; one pass is enough)
        subprocess.run([exe, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--user-data-dir={prof}",
                        "--no-first-run", f"--window-size={width},{height}", "--virtual-time-budget=15000",
                        f"--screenshot={out}", url], check=True, timeout=120, capture_output=True)
    finally:
        shutil.rmtree(prof, ignore_errors=True)


def crop_tail(img):
    """Cut the empty page background below the last card."""
    g = img.convert("L")
    bg = g.getpixel((2, img.height - 2))
    for y in range(img.height - 1, 0, -8):
        row = g.crop((0, y, img.width, y + 1)).getextrema()
        if row[0] < bg - 6 or row[1] > bg + 6:
            return img.crop((0, 0, img.width, min(img.height, y + 40)))
    return img


def film(a, url):
    """The game from its first second to its last, one picture of the page every a.film game seconds"""
    with open(os.path.join(ROOT, "runs", a.run, "g00", "LuaUI", "Config", "live_series.txt"), encoding="utf-8") as fh:
        end = int(fh.read().split("\n")[-2].split()[0]) // 30
    end = min(end, a.to * 60) if a.to else end
    times = [*range(0, end, a.film), end]
    with tempfile.TemporaryDirectory() as tmp:
        def one(t):
            out = os.path.join(tmp, f"{t}.png")
            shoot(f"{url}&film&hide={a.hide}&t={t // 60}:{t % 60:02d}", a.width, a.height, out)
            with Image.open(out) as im:
                return im.convert("RGB").resize((a.gif_width, round(a.height * a.gif_width / a.width)), Image.LANCZOS)
        with ThreadPoolExecutor(5) as pool:
            frames = list(pool.map(one, times))
    frames = squeeze(frames)
    slim(a.out, frames, [170] * (len(frames) - 1) + [3000])
    print(f"{a.out}: {len(frames)} frames to {end // 60}:{end % 60:02d}, {os.path.getsize(a.out) // 1024} KB")


def squeeze(frames, keep=14):
    """The pictures without their empty bands: rows of one colour in every frame, all but `keep` of each run of them. The page's time bar stands at
    the foot of a tall window, and a third of the filmed game was nothing (2027-01-02)"""
    px = [np.asarray(f) for f in frames]
    blank = np.all([(p == p[:, :1]).all(axis=(1, 2)) for p in px], axis=0)
    rows, run = [], 0
    for y, b in enumerate(blank):
        run = run + 1 if b else 0
        if run <= keep:
            rows.append(y)
    return [Image.fromarray(p[rows]) for p in px]


def slim(path, frames, durations):
    """The GIF with one palette and only the pixels that changed in each frame: the map's picture is stored once"""
    pal = frames[len(frames) * 3 // 4].quantize(colors=200, dither=Image.Dither.NONE)
    idx = [np.array(f.quantize(palette=pal, dither=Image.Dither.NONE)) for f in frames]
    out = []
    for i, now in enumerate(idx):
        p = Image.fromarray(now if i == 0 else np.where(now == idx[i - 1], 255, now).astype(np.uint8), "P")
        p.putpalette((pal.getpalette() + [0] * 768)[:768])
        out.append(p)
    out[0].save(path, save_all=True, append_images=out[1:], duration=durations, loop=0, transparency=255, disposal=1,
                optimize=False)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", default="")
    ap.add_argument("--out", default=os.path.join(ROOT, "docs", "live_page.gif"))
    ap.add_argument("--theme", default="dark")
    ap.add_argument("--port", type=int, default=8790)
    ap.add_argument("--width", type=int, default=1400)
    ap.add_argument("--height", type=int, default=2560, help="the page with its sections closed; the time bar stands at its end")
    ap.add_argument("--view", type=int, default=860, help="viewport height of the camera, page pixels")
    ap.add_argument("--film", type=int, default=0, help="game seconds between two pictures of the whole game")
    ap.add_argument("--to", type=int, default=0, help="film only the first so many minutes")
    ap.add_argument("--hide", default="", help="layers of the map left out, by name: orders,... (a late 4v4 is all arrows with them)")
    ap.add_argument("--gif-width", type=int, default=960)
    a = ap.parse_args()

    url = f"http://localhost:{a.port}/?theme={a.theme}" + (f"&run={a.run}" if a.run else "")
    if a.film:
        return film(a, url)
    tmp = os.path.join(tempfile.gettempdir(), "live_page_full.png")
    shoot(url, a.width, a.height, tmp)
    page = crop_tail(Image.open(tmp).convert("RGB"))
    last = max(0, page.height - a.view)
    # rest on each screenful, glide between them: a stop every view height, a few frames of travel in between
    stops = list(range(0, last, a.view - 140)) + [last]
    frames, durations = [], []
    scale = a.gif_width / page.width

    def grab(y):
        f = page.crop((0, y, page.width, y + a.view))
        return f.resize((a.gif_width, round(a.view * scale)), Image.LANCZOS)

    for i, y in enumerate(stops):
        frames.append(grab(y))
        durations.append(2600 if i else 3200)
        if i + 1 < len(stops):
            for k in range(1, 6):
                t = k / 6
                e = t * t * (3 - 2 * t)  # smoothstep: the camera eases in and out
                frames.append(grab(round(y + (stops[i + 1] - y) * e)))
                durations.append(70)
    pal = [f.quantize(colors=128, method=Image.MEDIANCUT, dither=Image.NONE) for f in frames]
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    pal[0].save(a.out, save_all=True, append_images=pal[1:], duration=durations, loop=0, optimize=True, disposal=1)
    print(f"{a.out}: {len(frames)} frames, page {page.width}x{page.height}, {os.path.getsize(a.out) // 1024} KB")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""
Animated GIF of the live page (tools/live.py) for the README: one full-page screenshot taken by a headless Chromium
(Edge or Chrome, in a throwaway profile so the owner's browser is untouched), then a camera that pans down through the
page and rests on each section: who is ahead, the battlefield, the largest problems, what decided the game and the game
over time, then the titles of the sections behind it.

    python tools/live.py &                       # the page must be served
    python tools/make_live_gif.py [--run rs107] [--out docs/live_page.gif] [--theme dark] [--width 1400] [--gif-width 960]

Plays nothing: it only reads the page.
"""
import argparse
import os
import shutil
import subprocess
import tempfile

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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", default="")
    ap.add_argument("--out", default=os.path.join(ROOT, "docs", "live_page.gif"))
    ap.add_argument("--theme", default="dark")
    ap.add_argument("--port", type=int, default=8790)
    ap.add_argument("--width", type=int, default=1400)
    ap.add_argument("--height", type=int, default=2560, help="the page with its sections closed; the time bar stands at its end")
    ap.add_argument("--view", type=int, default=860, help="viewport height of the camera, page pixels")
    ap.add_argument("--gif-width", type=int, default=960)
    a = ap.parse_args()

    url = f"http://localhost:{a.port}/?theme={a.theme}" + (f"&run={a.run}" if a.run else "")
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

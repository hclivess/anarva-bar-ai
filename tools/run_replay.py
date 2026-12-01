"""Play BAR replays headless with the analyzer widget and keep their logs.

usage: python run_replay.py <out_root> <demo.sdfz> [more.sdfz ...] [--par 4] [--minutes 12]
Each replay gets <out_root>/<demo name>/infolog.txt with [REPLAY] lines.
"""
import argparse
import os
import re
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor

BAR_DATA = r"C:\Hry\Beyond-All-Reason\data"
ENGINE_DIR = os.path.join(BAR_DATA, "engine")


def engine_for(demo):
    """Replays need the exact engine they were recorded with; its version ends the file name."""
    m = re.search(r"_(\d{4}\.\d{2}\.\d{2})\.sdfz$", demo)
    exe = os.path.join(ENGINE_DIR, f"recoil_{m.group(1)}", "spring-headless.exe") if m else ""
    return exe if os.path.exists(exe) else None
HERE = os.path.dirname(os.path.abspath(__file__))


def demo_end_frame(demo):
    """The last keyframe in the demo stream (NETMSG_KEYFRAME, id 1, carries the frame number): where the game ended.
    The header's gameTime is 0 in our demos (ours-smk370), so the stream is read."""
    import gzip
    import struct
    try:
        b = gzip.open(demo).read()
        hs, = struct.unpack_from("<i", b, 20)  # magic[16], version, headerSize
        ss, = struct.unpack_from("<i", b, 16 + 8 + 256 + 16 + 8)  # versionString[256], gameID[16], unixTime, scriptSize
        p, last = hs + ss, 0
        while p + 9 <= len(b):
            _, ln = struct.unpack_from("<fI", b, p)  # chunk: modGameTime, length, then the packet
            if b[p + 8] == 1:
                last = max(last, struct.unpack_from("<i", b, p + 9)[0])
            p += 8 + ln
        return last
    except (OSError, EOFError, struct.error):
        return 0


def play(args, demo):
    out = os.path.join(args.out, os.path.splitext(os.path.basename(demo))[0])
    if os.path.exists(os.path.join(out, "done")):
        log = os.path.join(out, "stdout.txt")
        if os.path.exists(log) and "[REPLAY] STAT" in open(log, errors="ignore").read():
            return out
        shutil.rmtree(out, ignore_errors=True)  # finished without data: play it again
    engine = engine_for(demo)
    if engine is None:
        print("no engine for", demo)
        return out
    os.makedirs(out, exist_ok=True)
    shutil.copytree(os.path.join(HERE, "replay_harness"), out, dirs_exist_ok=True)
    # parallel replays each need their own local server port
    port = 20000 + (abs(hash(demo)) % 20000)
    with open(os.path.join(out, "springsettings.cfg"), "a") as cfg:
        # analysis runs: loading several replays at once takes minutes; the engine's 30 s hang watchdog would kill them
        cfg.write(f"HostPortDefault = {port}\nHostPort = {port}\nHangTimeout = 0\n")
        end = demo_end_frame(demo)
        if end:
            # the analyzer quits past it: a demo without a game over (our games) otherwise plays on forever
            cfg.write(f"ReplayEndFrame = {end}\n")
    env = dict(os.environ, SPRING_DATADIR=BAR_DATA)
    with open(os.path.join(out, "stdout.txt"), "w") as log:
        # idle priority: a replay skipping at full speed starved the test games 35x (1 s vs 35 s per game minute,
        # 2026-11-25); it now only gets the CPU time the games leave over
        flags = getattr(subprocess, "IDLE_PRIORITY_CLASS", 0)
        p = subprocess.Popen([engine, "--write-dir", out, os.path.abspath(demo)], env=env, stdout=log,
                             stderr=subprocess.STDOUT, cwd=out, creationflags=flags)
        # tools/batch.py suspends this engine while test games run (it starved them even at idle priority)
        pidfile = os.path.join(os.path.dirname(os.path.abspath(args.out)), "replay_engine.pid")
        try:
            open(pidfile, "w").write(str(p.pid))
        except OSError:
            pass
        try:
            p.wait(timeout=args.minutes * 60)
        except subprocess.TimeoutExpired:
            p.kill()
    open(os.path.join(out, "done"), "w").close()
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("demos", nargs="*")
    ap.add_argument("--list", help="file with one replay path per line (avoids xargs batching into several runners)")
    ap.add_argument("--par", type=int, default=4)
    ap.add_argument("--minutes", type=float, default=12.0)
    args = ap.parse_args()
    args.out = os.path.abspath(args.out)
    if args.list:
        args.demos += [l.strip() for l in open(args.list, encoding="utf-8") if l.strip()]  # the engine resolves --write-dir against its own cwd
    os.makedirs(args.out, exist_ok=True)
    with ThreadPoolExecutor(args.par) as ex:
        for out in ex.map(lambda d: play(args, d), args.demos):
            print(out, flush=True)


if __name__ == "__main__":
    main()

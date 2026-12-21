"""What players say in game, read from the demos' own chat packets: the source for Anarvā's chat (`Brain::chat`).

Owner, 2026-12-21: "btw please add chit chat please" / "trash talk the opponent a bit when you dunk on him, study best
players chats".

A demo (.sdfz) is a gzip of the Spring demo header, the start script, then chunks {f32 game seconds, u32 length,
packet}. A chat is packet 7: {u8 7, u8 size, u8 from, u8 dest, text NUL}; dest 252 is allies, 253 spectators, 254
everyone (Spring `ChatMessage`). The script names the players.

Usage:
  python -I tools/chat_study.py one <demo.sdfz>              every line said, with second and speaker
  python -I tools/chat_study.py winners [--limit N]         lines said to everyone by 1v1 winners (runs/replays.db),
                                                            grouped by when: start, mid-game, after a kill, the end
"""
import gzip
import json
import re
import sqlite3
import struct
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NETMSG_CHAT = 7
TO = {252: "allies", 253: "spectators", 254: "all"}


def read(demo):
    """(names by player number, [(second, player, dest, text)]) of one demo; ([], []) if it is not a demo."""
    raw = gzip.open(demo).read()
    if raw[:16] != b"spring demofile\0":
        return {}, []
    # header after the magic: version, headerSize, then (past versionString 256 + gameID 16 + unixTime 8) scriptSize,
    # demoStreamSize
    version, head = struct.unpack_from("<ii", raw, 16)
    script_size, stream_size = struct.unpack_from("<ii", raw, 16 + 8 + 256 + 16 + 8)
    script = raw[head:head + script_size].decode("latin1", "replace")
    names = {}
    for m in re.finditer(r"\[player(\d+)\]\s*\{([^}]*)\}", script, re.I):
        n = re.search(r"name=([^;]*);", m.group(2), re.I)
        if n:
            names[int(m.group(1))] = n.group(1)
    out = []
    i, end = head + script_size, head + script_size + stream_size
    while i + 8 <= min(end, len(raw)):
        t, ln = struct.unpack_from("<fI", raw, i)
        p = raw[i + 8:i + 8 + ln]
        i += 8 + ln
        if len(p) >= 5 and p[0] == NETMSG_CHAT:
            text = p[4:].split(b"\0")[0].decode("utf-8", "replace")
            out.append((t, p[2], p[3], text))
    return names, out


def demos():
    """(demo path, winner names) of every 1v1 in the replay library whose file is here."""
    c = sqlite3.connect(ROOT / "runs" / "replays.db")
    rows = c.execute("SELECT file, winners FROM replays WHERE format='1v1' AND file IS NOT NULL").fetchall()
    for f, w in rows:
        p = next((q for q in (Path(f), ROOT / f, ROOT / "ref" / "lib" / f, ROOT / "ref" / "lib_ranked_old" / f) if q.exists()), None)
        if p:
            yield p, set(json.loads(w or "[]"))


def winners(limit):
    said = Counter()
    where = {}
    n = 0
    for demo, won in demos():
        try:
            names, lines = read(demo)
        except (OSError, EOFError, struct.error):
            continue
        n += 1
        last = max((l[0] for l in lines), default=0)
        for t, who, dest, text in lines:
            name = names.get(who, "")
            if dest != 254 or (won and name not in won):
                continue
            when = "start" if t < 60 else ("end" if last - t < 30 else "mid")
            k = (when, text.strip().lower())
            said[k] += 1
            where.setdefault(k, demo.name)
        if limit and n >= limit:
            break
    print(f"{n} 1v1 demos read; lines winners said to everyone, most said first, by when:")
    for when in ("start", "mid", "end"):
        print(f"== {when}")
        for (w, text), c in said.most_common():
            if w == when:
                print(f"{c:4d}  {text}")


def main(argv):
    if len(argv) >= 2 and argv[0] == "one":
        names, lines = read(argv[1])
        for t, who, dest, text in lines:
            print(f"{int(t) // 60:2d}:{int(t) % 60:02d} {names.get(who, who)} -> {TO.get(dest, dest)}: {text}")
    elif argv and argv[0] == "winners":
        winners(int(argv[argv.index("--limit") + 1]) if "--limit" in argv else 0)
    else:
        print(__doc__)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

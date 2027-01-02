"""What each kind of unit killed for what was lost of it, over many games and both sides, by metal and by last hit (`live.track_deaths`): the
check on what we believe a unit is worth. A last hit gives all of a kill to who struck last, so long reach and big hits read a little
high. `python -P -X utf8 tools/unit_trades.py v1a244 v1a271 [kind code ...]`: first and last game, then kinds to show whatever they lost"""
import collections, os, sqlite3, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__))))


def trades(deaths, defs):
    """(metal lost, metal killed) by kind, of finished units: `deaths` (frame, team, kind, x, z, built, killer's team, killer's kind),
    `defs` {kind: (metal, fights and walks or flies)}"""
    lost, killed = collections.Counter(), collections.Counter()
    for _, _, kind, _, _, built, _, by in (d[:8] for d in deaths):
        by = (by or "").strip("~")
        if kind not in defs or built < 100:
            continue
        if defs[kind][1]:
            lost[kind] += defs[kind][0]
        if by in defs and defs[by][1]:
            killed[by] += defs[kind][0]
    return lost, killed


def main(a):
    import live
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    c = sqlite3.connect(f"file:{root}/runs/replays_deep.db?mode=ro".replace("\\", "/"), uri=True)
    defs = {n: (m, bool(w and not b and not s)) for n, m, w, b, s in c.execute("select name,cost_m,armed,builder,static from unitdefs")}
    lo, hi = (int(x.replace("v1a", "")) for x in a[:2])
    lost, killed, games = collections.Counter(), collections.Counter(), 0
    for n in range(lo, hi + 1):
        d = live.track_deaths(f"v1a{n}") if os.path.isdir(f"{root}/runs/v1a{n}") else None
        if not d:
            continue
        games += 1
        for total, one in zip((lost, killed), trades(d, defs)):
            total.update(one)
    enough = max(lost.values(), default=0) / 20
    rows = sorted(((killed[k] / m, k) for k, m in lost.items() if m >= enough), reverse=True)
    print(f"{games} games, kinds that lost {enough:.0f} metal or more: killed for each metal lost")
    for r, k in rows + [(killed[k] / max(lost[k], 1), k) for k in a[2:]]:
        print(f"  {live.hum(k):26} {r:5.2f}   lost {lost[k]:8.0f}  killed {killed[k]:8.0f}")


if __name__ == "__main__":
    main(sys.argv[1:])

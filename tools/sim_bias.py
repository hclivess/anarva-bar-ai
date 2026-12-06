"""The 30 s economy forecast against what happened: each `[ANV-SIM]` line's `in30 m= e=` set against the stores the line
logged 30 game seconds (900 frames) later, by minute (mean signed error and mean absolute error).

A forecast biased high on energy prices energy too low (Eco::p_e) and values a Solar at nothing while the store sits at
0 (sim self68: +75..+231 at 3:00-9:00, before the builders' planned jobs were in the forecast).

    python -I tools/sim_bias.py runs/sim/self69/g00 [infolog name]
"""
import re
import sys
from pathlib import Path

LINE = re.compile(r"\[ANV-SIM\] f=(\d+) m=([-\d.]+)/\S+ e=([-\d.]+)/\S+ .*?\| in30 m=([-\d.]+) e=([-\d.]+)")


def read(path):
    out = {}
    for ln in Path(path).read_text(encoding="utf-8", errors="replace").splitlines():
        m = LINE.search(ln)
        if m:
            f, mm, e, pm, pe = m.groups()
            out[int(f)] = (float(mm), float(e), float(pm), float(pe))
    return out


def main():
    g = Path(sys.argv[1])
    name = sys.argv[2] if len(sys.argv) > 2 else "infolog.txt"
    st = read(g / name if g.is_dir() else g)
    rows = {}
    for f, (_, _, pm, pe) in st.items():
        later = st.get(f + 900)
        if not later:
            continue
        r = rows.setdefault(f // 1800, [])
        r.append((pm - later[0], pe - later[1]))
    print("min  n   metal: bias  |err|   energy: bias  |err|")
    for k in sorted(rows):
        r = rows[k]
        n = len(r)
        print(f"{k:3d} {n:3d}   {sum(x[0] for x in r)/n:8.0f} {sum(abs(x[0]) for x in r)/n:6.0f}"
              f"   {sum(x[1] for x in r)/n:8.0f} {sum(abs(x[1]) for x in r)/n:6.0f}")


if __name__ == "__main__":
    main()

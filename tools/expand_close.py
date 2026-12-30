"""expand_close.py <infolog>...: when the chosen order said our next extractors would stand (`xt=`), closed with when they stood.

Every order of a builder (`[ANV-ORDER] ... order <job> > ...`) is chosen from plans whose value rests on the spots they open
and when (`x`, the opening's largest part). The plan of the job it puts first says so as `xt=1@16/2@106/...`: the next
extractor 16 s from then, the second 106 s. Set against the extractors finished after that second, told as the median of
said over took, with how many forecasts land within half to twice, too soon and too late. A forecast whose extractor never
stood is counted apart (`never`), so an order that was dropped is not left out.
"""
import re
import statistics
import sys
from pathlib import Path

GOT = re.compile(r"([a-z]+@-?\d+,-?\d+):got=[^\[]*\[[^\]]*?\bxt=([\d@./*]+)")
FIRST = re.compile(r"\[ANV-ORDER\] f=(\d+) u=(\d+) n=\d+ .*?\border ([a-z]+@-?\d+,-?\d+)")
BUILT = re.compile(r"\[f=(\d+)\].*\[ANV\] built (?:arm|cor|leg)mex(?:t\d+)? t=")
PLANS = re.compile(r"\[ANV-[A-Z]+\] f=(\d+) u=(\d+) .*?\bxt=")


def read(lines):
    """([(second, {n: seconds from then})] of each order's chosen plan, [second an extractor stood])"""
    plans, said, stood = {}, [], []
    for line in lines:
        if m := BUILT.search(line):
            stood.append(int(m[1]) / 30)
        elif m := FIRST.search(line):
            if xt := plans.get((m[1], m[2]), {}).get(m[3]):
                said.append((int(m[1]) / 30, xt))
        elif m := PLANS.search(line):
            at = plans.setdefault((m[1], m[2]), {})
            for job, xt in GOT.findall(line):
                at[job] = {int(n): float(s.split("*")[0]) for n, s in (p.split("@") for p in xt.split("/") if "@" in p)}
    return said, sorted(stood)


def close(said, stood, end):
    """[(second told, n, seconds said, seconds it took or None when it never stood)] for what was due before `end`"""
    out = []
    for at, xt in said:
        after = [s - at for s in stood if s > at]
        for n, secs in xt.items():
            if at + secs <= end:
                out.append((at, n, secs, after[n - 1] if n <= len(after) else None))
    return out


def main(paths):
    """print each game's forecasts by the extractor they speak of"""
    for path in paths:
        lines = Path(path).read_text(encoding="utf8", errors="replace").splitlines()
        said, stood = read(lines)
        last = [int(m[1]) / 30 for line in lines[-400:] if (m := re.search(r"\[f=(\d+)\]", line))]
        rows = close(said, stood, max(last, default=0.0))
        print(f"{path}: {len(said)} orders with a forecast, {len(stood)} extractors stood")
        for n in sorted({r[1] for r in rows}):
            all_n = [r for r in rows if r[1] == n]
            took = [(s, t) for _, _, s, t in all_n if t is not None]
            if not took:
                print(f"  next {n:>2}: {len(all_n)} told, none stood")
                continue
            r = [s / t for s, t in took]
            near = sum(0.5 <= x <= 2 for x in r)
            print(
                f"  next {n:>2}: {len(all_n):>4} told, said {statistics.median(s for s, _ in took):.0f} s, took "
                f"{statistics.median(t for _, t in took):.0f} s, {statistics.median(r):.2f}x; within half to twice {near}, "
                f"too soon {sum(x < 0.5 for x in r)}, too late {sum(x > 2 for x in r)}, never {len(all_n) - len(took)}"
            )


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    main(sys.argv[1:])

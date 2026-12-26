"""What each part of the AI was set to do over one game, as text (the live page's Stances card): the army's stance by
minute (time in each, our army metal, theirs as reckoned and the truth), every raid party and how it
ended, hunts, the commander's states, builder retreats, guard posts and what the economy was short of.

    python -I tools/stances.py <run>
"""
import os
import sys
from collections import Counter

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import live  # noqa: E402


def mm(t):
    return f"{int(t) // 60}:{int(t) % 60:02d}"


def spans(rows, end):
    """Seconds in each state from rows [t, state, ...] (each state lasts until the next row)."""
    c = Counter()
    for i, r in enumerate(rows):
        c[r[1]] += (rows[i + 1][0] if i + 1 < len(rows) else end) - r[0]
    return c


def main(run):
    D = live.data(run, wait=True)
    S, P = D["stances"], D["pts"]
    end = max([p["t"] for p in P] + [a[0] for a in S["army"]] + [0])
    print(f"{run}: {D.get('result') or ''} game to {mm(end)}")
    print("\nWhat is wrong (/api/flags):")
    for f in live.folded(live.flags(D), D.get("names") or {}):
        print(f"  {f['when']:>5} {f['part']:<16} {f['what']}{' x%d' % f['n'] if f['n'] > 1 else ''}: {f['evidence']}")
    A = S["army"]
    if A:
        tot = spans(A, end)
        print("\nArmy stance, time in each:", ", ".join(f"{k} {mm(v)} ({100 * v / max(1, end - A[0][0]):.0f}%)"
                                                     for k, v in tot.most_common()))
        truth = {p["t"] // 60: p["them"].get("army") for p in P if p.get("them")}
        mine = {p["t"] // 60: p["us"].get("army") for p in P if p.get("us")}
        print("army metal: ours and theirs from the harness, theirs as reckoned (budget=) and of it out of sight (unknown_m=)")
        print(f"{'min':>4} {'stance (most of the minute)':<28} {'n':>3} {'ours':>6} {'reckoned':>8} {'unseen':>7} {'truth':>6}")
        for m in range(int(A[0][0] // 60), int(end // 60) + 1):
            rows = [a for a in A if a[0] // 60 == m]
            if not rows:
                continue
            st = spans(rows, (m + 1) * 60).most_common()
            last = rows[-1]
            print(f"{m + 1:>4} {', '.join(f'{k} {v:.0f}s' for k, v in st):<28} {last[2]:>3} {mine.get(m) or 0:>6.0f} "
                  f"{(last[8] if len(last) > 8 else 0) or 0:>8.0f} {(last[9] if len(last) > 9 else 0) or 0:>7.0f} "
                  f"{truth.get(m) or 0:>6}")
    Q = S.get("squads") or []
    if Q:
        # each group's option as it changed (`[ANV-STANCE]`): how often each was taken, and the last few
        print(f"\nGroups' options ({len(Q)} changes):", ", ".join(f"{k} {v}" for k, v in Counter(q[5] for q in Q).most_common()))
        for q in Q[-8:]:
            print(f"  {mm(q[0])} #{q[1]} n={q[2]} at ({q[3]},{q[4]}) {q[5]} to ({q[6]},{q[7]}){f' #{q[8]}' if q[8] else ''} {q[9]}")
    print(f"\nRaid parties ({len(S['raids'])}):")
    for r in S["raids"]:
        print(f"  {mm(r[0])}-{mm(r[1]) if r[1] is not None else '...'} {r[2]} of {r[3]} at {r[6]} ({r[4]},{r[5]}): {r[7]}")
    print(f"Hunts ({len(S['hunts'])}):", ", ".join(f"{mm(h[0])} {h[1]} with {h[2]}" for h in S["hunts"]) or "none")
    com = Counter(c[1] for c in S["com"])
    print("Commander:", ", ".join(f"{k} {v}" for k, v in com.most_common()) or "nothing logged")
    fl = Counter(f[1] for f in S["flee"])
    print("Builder retreat orders:", ", ".join(f"{k} {v}" for k, v in fl.most_common()) or "none")
    po = Counter(p[1] for p in S["posts"])
    print("Guard posts held:", ", ".join(f"{k} {v}" for k, v in po.most_common()) or "none")
    ec = spans(S["econ"], end)
    print("Economy short of (time):", ", ".join(f"{k} {mm(v)}" for k, v in ec.most_common()) or "-")
    # the decision tree as taken: part -> branch -> outcome, with counts (the live page's circuit)
    N, tree = S["names"], Counter((a, b, l) for _, a, b, l in S["tree"])
    print("\nThe decision tree as taken (part > branch > outcome: times):")
    for a in dict.fromkeys(a for a, _, _ in tree):
        tot = sum(v for (x, _, _), v in tree.items() if x == a)
        print(f"  {N[a]} ({tot})")
        for b in dict.fromkeys(b for x, b, _ in sorted(tree, key=lambda k: -tree[k]) if x == a):
            sub = {l: v for (x, y, l), v in tree.items() if x == a and y == b}
            leaves = ", ".join(f"{N[l]} {v}" for l, v in sorted(sub.items(), key=lambda kv: -kv[1]) if N[l] != N[b])
            print(f"    {N[b]} {sum(sub.values())} ({100 * sum(sub.values()) / tot:.0f}%){': ' + leaves if leaves else ''}")


if __name__ == "__main__":
    main(sys.argv[1])

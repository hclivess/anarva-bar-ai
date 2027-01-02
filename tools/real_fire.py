"""What each weapon of ours really did in real games, by kind and weapon: hits, damage a hit, and its share of the kind's damage, from the hits on
the tapes (`E 17 enemy attacker damage weapon`). Shows damage the unit files put in custom parameters (bomblets, burning ground, lightning that
jumps, sweeps) beside the weapon itself. `python -P -X utf8 tools/real_fire.py v1a271 [kind ...]`"""
import collections, glob, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


def hits(lines):
    """({weapon id: name}, [(frame, attacker, damage, weapon id)]) of a tape's lines"""
    names, asked, got, frame = {}, {}, [], 0
    for l in lines:
        if l.startswith("E 17 "):
            p = l.split()
            if len(p) >= 6:
                got.append((frame, int(float(p[3])), float(p[4]), int(float(p[5]))))
        elif l.startswith("E 3 "):
            frame = int(float(l.split()[2]))
        elif "WeaponDef_getName " in l:
            p = l.split()
            asked[p[1]] = int(p[3])
        elif l.startswith("K ") and (p := l.split(maxsplit=3))[1] in asked and len(p) > 3:
            names[asked.pop(p[1])] = p[3].strip()
    return names, got


def main(a):
    import live, watch
    run, want = a[0], set(a[1:])
    units, *_ = watch.track(run)
    kind = {i: k for i, (ours, _, k, _) in units.items() if ours and not isinstance(i, tuple)}
    total = collections.defaultdict(lambda: [0, 0.0])
    names = {}
    for p in glob.glob(f"runs/{run}/g00/tape_[0-9]*.txt"):
        n, got = hits(open(p, encoding="utf8", errors="replace"))
        names.update(n)
        for _, who, dmg, w in got:
            if who in kind and (not want or kind[who] in want):
                t = total[kind[who], w]
                t[0] += 1
                t[1] += dmg
    whole = collections.Counter()
    for (k, _), (_, d) in total.items():
        whole[k] += d
    for (k, w), (n, d) in sorted(total.items(), key=lambda x: (-whole[x[0][0]], -x[1][1])):
        if d >= whole[k] / 50:
            print(f"  {live.hum(k):22} {names.get(w, w)!s:44} hits {n:6} a hit {d / n:7.1f}  {100 * d / whole[k]:3.0f}% of its {whole[k]:.0f}")


if __name__ == "__main__":
    main(sys.argv[1:])

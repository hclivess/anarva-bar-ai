"""Our players' metal income beside Liduric's (the Fallendell 3v3 of 2027-01-01, capture `ours-bar` in replays_deep.db), minute by minute:
which of ours grows (`[ANV-ROLE]`), what each makes a second, its energy, and the army the side holds. Another map and another game: a
yardstick of how a grower grows, never a win or a loss.

  python -I -X utf8 tools/vs_grower.py runs/sim/es_gr_1 [runs/v1a268 ...]"""
import glob, os, re, sys

# metal and energy a second of Liduric at each minute (`eco_curve.py ours-bar`)
HIS = {2: (8, 187), 4: (15, 225), 6: (19, 292), 8: (37, 462), 10: (31, 716), 12: (39, 769), 14: (46, 1597), 16: (66, 1877), 18: (83, 3161),
       20: (107, 4819), 24: (139, 8233), 28: (471, 17432), 32: (405, 25733), 36: (569, 45283), 40: (894, 83560)}
STAT = re.compile(r"\[HARNESS\] stats f=(\d+) dead=(\w+) team=(\d+) .*?army_m=([\d.-]+) .*?m_inc=([\d.-]+) e_inc=([\d.-]+)")
ROLE = re.compile(r"\[ANV-ROLE\] f=(\d+) (grows|arms|guards)")


def read(run):
    """(stats {(team, minute): (army, metal, energy)}, roles [(minute, team, word)]) of a run"""
    g = os.path.join(run, "g00")
    stats, roles = {}, []
    for path in sorted(glob.glob(os.path.join(g, "infolog*.txt"))):
        own = re.search(r"infolog_t(\d+)", path)
        for line in open(path, encoding="utf8", errors="replace"):
            if "[HARNESS] stats" in line and (m := STAT.search(line)) and m[2] == "false":
                stats[int(m[3]), round(int(m[1]) / 1800)] = tuple(float(x) for x in m.group(4, 5, 6))
            elif "[ANV-ROLE]" in line and (m := ROLE.search(line)):
                tag = re.search(r"@t(\d)", line)
                roles.append((int(m[1]) / 1800, int(tag[1] if tag else own[1] if own else 0), m[2]))
    return stats, sorted(roles)


def main():
    for run in sys.argv[1:]:
        stats, roles = read(run)
        print(f"== {run}  " + ", ".join(f"T{t} {w} {m:.1f}" for m, t, w in roles[:8]))
        who = [t for _, t, w in roles if w == "grows"]
        half = (max((t for t, _ in stats), default=0) + 1) // 2
        print("min | Liduric m/e |" + "".join(f"  T{t}{'*' if t in who else ' '} m/e    " for t in range(half)) + "| army ours v theirs")
        for m in HIS:
            at = {t: stats[t, m] for t in range(2 * half) if (t, m) in stats}
            if at:
                one = "".join(f"{at[t][1]:6.0f}/{at[t][2]:<6.0f}" if t in at else "      -      " for t in range(half))
                army = [sum(v[0] for t, v in at.items() if (t < half) == us) for us in (True, False)]
                print(f"{m:3d} | {HIS[m][0]:4d}/{HIS[m][1]:<6d} |{one}| {army[0]:6.0f} v {army[1]:.0f}")


if __name__ == "__main__":
    main()

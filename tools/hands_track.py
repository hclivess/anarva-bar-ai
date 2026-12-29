# the record both sides' handling is read from (hands*.py): fights.defs by name, and watch.track with every building added from
# live_units_hist.txt (the track holds nearly none: construction turrets and towers were missing from the first count, 2026-12-29)
import collections, watch, fights
Kind = collections.namedtuple('Kind', 'metal reach building flies armed')
def kinds(raw=None):
    # fights.defs: (metal, reach, flies, stands, armed, ...); the first count read the middle two the wrong way round
    return {k: Kind(v[0], v[1], bool(v[3]), bool(v[2]), bool(v[4])) for k, v in (raw or fights.defs()).items()}
D = kinds()
def buildings(lines, D=D):
    # {id: (ours?, team, kind, [(frame, x, z, health %, None, None)])}, and the frame each was last there
    out, last, f, end = {}, {}, None, 0
    for l in lines:
        c = l.rstrip('\n').split('\t')
        if len(c) == 1:
            if c[0].isdigit(): f = end = int(c[0])
        elif len(c) >= 7 and f is not None and c[0].isdigit() and c[1] in D and D[c[1]].building:
            k = ('b', c[0], c[1], c[3], c[4])
            out.setdefault(k, (int(c[0]) < 4, int(c[0]), c[1], []))[3].append((f, float(c[3]), float(c[4]), float(c[5]), None, None))
            last[k] = f
    return out, {k: v for k, v in last.items() if v < end}
def track(run):
    u, ds, end, _ = watch.track(run)
    u = {i: v for i, v in u.items() if v[2] in D and v[3] and not D[v[2]].building}
    dead = {x[1]: x[0] for x in ds if x[1] in u}
    with open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt', encoding='utf8', errors='replace') as fh:
        b, gone = buildings(fh)
    u.update(b); dead.update(gone)
    return u, ds, end, dead

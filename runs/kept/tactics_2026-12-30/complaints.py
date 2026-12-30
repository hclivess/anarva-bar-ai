"""The owner's remarks of 2026-12-30 on Forge, each as a number, for any game's infolog of ours.
Usage: python -I -X utf8 complaints.py <infolog> [<infolog> ...] [--to M]   (one column a game, all to the same minute)"""
import collections, re, sys

HOME_TURN = 500  # elmos: nearer to the start than this is "home" (the army's place is given to the elmo)


def read(path, to):
    n = collections.Counter()
    f, prev, start, last_army = 0, None, None, None
    jam = collections.Counter()
    free = []
    for l in open(path, errors='replace'):
        m = re.search(r'\]\[f=0*(\d+)\]', l)
        f = int(m[1]) if m else f
        if '[ANV' not in l:
            continue
        m = re.search(r'\[ANV-\w+\] f=(\d+)', l)
        if m:
            f = int(m[1])
        if f > to * 1800:
            continue
        n['minutes'] = max(n['minutes'], f // 1800)
        m = re.search(r'\[ANV-START\] box=.*best=\((-?\d+),(-?\d+)\)', l)
        if m:
            start = (int(m[1]), int(m[2]))
        m = re.search(r'\[ANV-ARMY\] f=\d+ (\w+)( kept)? \((-?\d+),(-?\d+)\) n=(\d+)', l)
        if m and f >= 18000 and start:
            home = abs(int(m[3]) - start[0]) + abs(int(m[4]) - start[1]) < HOME_TURN
            n['army turns home'] += bool(home and prev is False)
            n['army decisions'] += 1
            prev = home
        m = re.search(r'\[ANV-RAIDP\] f=\d+ (none: free=(\d+)|sent n=(\d+))', l)
        if m and m[2]:
            free.append(int(m[2]))
        if m and m[3]:
            n['attacks sent'] += 1
            n['units in attacks'] += int(m[3])
            n['attacks of 10+'] += int(m[3]) >= 10
        m = re.search(r'\[ANV\] built (\w+) t=', l)
        if m:
            k = m[1]
            n['jammer vehicles/bots'] += k in ('coreter', 'armjam', 'legavjam', 'armaser', 'corspec', 'legajam')
            n['spy bots'] += k in ('armspy', 'corspy')
            n['radar planes'] += k in ('corawac', 'armawac')
            n['Advanced Fusions'] += k in ('corafus', 'armafus', 'legafus')
            n['vents used'] += k in ('corgeo', 'armgeo', 'leggeo')
            n['strong units (gantry)'] += k in ('corkorg', 'corjugg', 'armbanth', 'armthor')
        m = re.search(r'\[ANV-JAMMER\].*hides (-?[\d.]+)', l)
        if m:
            jam['none' if float(m[1]) < .005 else 'some'] += 1
        n['guns told to hold fire'] += '[ANV-FIRE]' in l and 'holds its fire' in l
        n['stepped in to fire'] += '[ANV-CLOSE]' in l
        n['sent home to mend at >50 % health'] += bool('[ANV-MEND]' in l and (h := re.search(r' hp=([\d.]+) to', l)) and float(h[1]) > .5)
        n['scout trips that ended dead'] += '[ANV-SCOUT]' in l and 'booked' in l and 'died=1' in l
    n['free to attack, mean'] = round(sum(free) / len(free), 1) if free else 0
    n['jammer orders hiding nothing, %'] = round(100 * jam['none'] / max(1, sum(jam.values())))
    return n


if __name__ == '__main__':
    a = sys.argv[1:]
    to = float(a.pop(a.index('--to') + 1)) if '--to' in a else 1e9
    games = [read(p, to) for p in a if p != '--to']
    for k in sorted({k for g in games for k in g}):
        print(f'{k:38}' + ''.join(f'{g[k]:>10}' for g in games))

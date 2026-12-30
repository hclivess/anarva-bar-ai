"""Hunts of a replay, version against version: sent, hunters, their metal, how they stood to it, what was left and why.
python -P -X utf8 hunts_sent.py <run> <log> [<log> ..]"""
import re, sys, sqlite3, collections
sys.path.insert(0, 'tools')
import watch
U = watch.track(sys.argv[1])[0]
C = dict(sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m from unitdefs'))
for log in sys.argv[2:]:
    T = open(log, encoding='utf8', errors='replace').read()
    n = us = them = saved = loss = hunters = m = dear = joint = 0
    left = collections.Counter()
    for x in re.finditer(r'\[ANV-HUNT\] f=\d+ left \w+ #\d+ at \([^)]*\) (no win|no free|not met|not worth|none that)', T): left[x[1]] += 1
    L = T.splitlines()
    for i, l in enumerate(L):
        q = re.search(r'\[ANV-HUNT\] f=(\d+) (\w+) #\d+ at \([^)]*\) n=(\d+) saved=(-?\d+) loss=(-?\d+) t=(\d+) us=(\d+) them=(\d+)', l)
        if not q: continue
        n += 1; hunters += int(q[3]); saved += int(q[4]); loss += int(q[5]); us += int(q[7]); them += int(q[8])
        s = next((re.search(r'members=([\d,]+)', k) for k in L[i + 1:i + 4] if 'ANV-SENT' in k), None)
        if s:
            c = sum(C.get(U[int(u)][2], 0) for u in s[1].split(',') if int(u) in U); m += c
            if c > 20 * C.get(q[2], 1e9): dear += 1
    joint = len(re.findall(r'\[ANV-TEAM\] f=\d+ joint', T))
    print(log[-18:], f'sent {n} hunters {hunters} metal sent {m:.0f} saved {saved} loss {loss} us/them {us}/{them} worth over 20x the raider {dear} joint {joint}', dict(left))

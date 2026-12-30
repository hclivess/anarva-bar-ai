"""Their first fighter: foretold by our plan's lab plus one unit (`their_first`, told), by when our plan's lab turns to the army (the first two [ANV-PLANARMY] from=), and when it stood in the record.
python -P -X utf8 clock_mirror.py <run> [..]"""
import sys, re, glob
sys.path.insert(0, 'tools'); sys.path.insert(0, 'runs/kept/openings_2026-12-30')
import watch, sqlite3
C = {n: (a, b, s) for n, a, b, s in sqlite3.connect('runs/replays_deep.db').execute('select name,armed,builder,static from unitdefs')}
for run in sys.argv[1:]:
    try: T = open(f'runs/{run}/g00/infolog.txt', encoding='utf8', errors='replace').read(); U = watch.track(run)[0]
    except Exception as e: print(run, type(e).__name__); continue
    told = re.findall(r'their first fighter at (\d+) s', T); pa = re.findall(r'ANV-PLANARMY\] f=(\d+) from=(\S+)', T)
    s = sorted(u[3][0][0] / 30 for u in U.values() if not u[0] and u[3] and u[2] in C and C[u[2]][0] and not C[u[2]][1] and not C[u[2]][2])
    ours = sorted(u[3][0][0] / 30 for u in U.values() if u[0] and u[3] and u[2] in C and C[u[2]][0] and not C[u[2]][1] and not C[u[2]][2])
    print(run, 'told', told[:1], 'plan turns to army', [f'{int(f)//30}s:{x}' for f, x in pa[:4]], '| theirs stood', [round(x) for x in s[:2]], 'ours', [round(x) for x in ours[:2]])

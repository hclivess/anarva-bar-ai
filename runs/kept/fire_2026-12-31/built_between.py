# What team 0 finished between two minutes, by kind and time: `<from> <to> <run>...`
import re,sys,collections
a,b=float(sys.argv[1])*60,float(sys.argv[2])*60
for run in sys.argv[3:]:
    t=open(f'runs/sim/{run}/g00/infolog.txt',encoding='utf8',errors='replace').read()
    d=collections.OrderedDict()
    seen=set()
    for m in re.finditer(r'\[ANV\] built (\w+) t=(\d+)s([^\n]*)',t):
        if a<=int(m[2])<b:
            tm=re.search(r'@t(\d)',m[3])
            if tm and tm[1]!='0': continue
            d.setdefault(m[1],[]).append(f'{int(m[2])//60}:{int(m[2])%60:02d}')
    print(run,' '.join(f'{k}x{len(v)}({v[0]}..{v[-1]})' for k,v in d.items()))

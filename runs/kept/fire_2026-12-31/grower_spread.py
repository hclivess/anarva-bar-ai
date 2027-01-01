# Per version and start: when the growing player's first advanced lab stood, its income at 14 and 20, what the side lost by 20
import re,sys,os
for v in sys.argv[1:]:
    out=[];I=[]
    for s in (1,3,4,5):
        p=f'runs/sim/es_{v}_{s}/g00/infolog.txt'
        if not os.path.exists(p): out.append('-');continue
        t=open(p,encoding='utf8',errors='replace').read()
        L=[int(m[2]) for m in re.finditer(r'\[ANV\] built ((?:arm|cor|leg)(?:alab|avp|aap)) t=(\d+)s[^\n]*',t) if '@t' not in m[0] or '@t0' in m[0]]
        inc={}
        for m in re.finditer(r'stats f=(\d+)[^\n]*?team=0 [^\n]*?m_inc=([\d.]+)',t): inc[int(m[1])//1800]=float(m[2])
        a=f'{min(L)//60}:{min(L)%60:02d}' if L else 'none'
        out.append(f'{a} {inc.get(14,0):.0f}/{inc.get(20,0):.0f}'); I.append((inc.get(14,0),inc.get(20,0)))
    if I: print(f'{v:3}',' | '.join(out),' mean %.0f/%.0f'%tuple(sum(x)/len(I) for x in zip(*I)))

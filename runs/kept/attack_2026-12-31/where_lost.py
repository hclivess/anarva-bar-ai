"""Practice 4v4s: plain metal of ours that fell, by sort, period and distance from the nearest of our starts' buildings. args: seeds versions.."""
import re,sys,os,sqlite3,collections
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
def sort(k):
    m,a,b,s=ud[k]
    if k.endswith('com'): return 'commander'
    if not s: return 'extractor' if re.search('mex|moho',k) else 'tower' if a else 'building'
    return 'constructor' if b else 'fighter' if a else 'unarmed unit'
for v in sys.argv[2:]:
    S=collections.Counter(); N=collections.Counter(); P=collections.Counter(); K=collections.Counter(); kf=collections.Counter(); hl=0; miss=0
    for s in sys.argv[1].split(','):
        d=f'runs/sim/es_{v}_{s}/g00'; seen=set(); L=0
        for fn in('infolog.txt','infolog_t1.txt','infolog_t2.txt','infolog_t3.txt'):
            last={}
            for l in open(f'{d}/{fn}',encoding='utf8',errors='replace'):
                m=re.search(r'\[ANV\] lost (\w+) t=(\d+)s by=(\S+) at=\((-?\d+),(-?\d+)\) f=(\d+) u=(\d+)',l)
                if m and (m[7],m[6]) not in seen:
                    seen.add((m[7],m[6]))
                    if m[1] not in ud: miss+=1; continue
                    c=ud[m[1]][0]; q=sort(m[1]); S[q]+=c; N[q]+=1; P[min(3,int(m[2])//300)]+=c
                    if q=='fighter': K[m[1]]+=c; kf[m[3]]+=c
                m=re.search(r'\[HARNESS\] stats f=(\d+) .*?team=([0-3]) .*?lost_m=([\d.]+)',l)
                if m and fn=='infolog.txt': last[m[2]]=float(m[3])
            L+=sum(last.values())
        hl+=L
    t=sum(S.values()); print(v,f'log {t:.0f} harness {hl:.0f} no def {miss}',{k:f'{x:.0f} ({100*x/t:.0f}%, {N[k]})' for k,x in S.most_common()})
    print('  by 5 min',[round(P[i]) for i in range(4)],'| our fighters',[(k,round(x)) for k,x in K.most_common(8)],'| their killers',[(k,round(x)) for k,x in kf.most_common(8)])

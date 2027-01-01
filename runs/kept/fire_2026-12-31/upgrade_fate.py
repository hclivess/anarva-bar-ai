"""Each extractor upgrade the grower set out for before 16:00 and that never stood by 20:00: was a frame begun, how far did it get, did it fall, or was it never begun (last [ANV-GO] and who died):
python -P -X utf8 upgrade_fate.py es_ha_1 ..."""
import re,os,sys,collections; os.chdir('C:/Users/cyphernormie/bar'); sys.path.insert(0,'tools'); import live
T=collections.Counter(); E=[]
for v in sys.argv[1:]:
    L=open(f'runs/sim/{v}/g00/infolog.txt',encoding='utf8',errors='replace').read(); h=live.history('sim/'+v); K=h['kinds']; G=collections.defaultdict(list)
    D=live.track_deaths('sim/'+v); D=D['rows'] if isinstance(D,dict) else D
    for m in re.finditer(r'\[ANV-GO\] f=(\d+) u=(\d+) (?:arm|cor|leg)moho@(\d+),(\d+) v=\S+ t=([\d.]+)',L): G[(int(m[3]),int(m[4]))].append((int(m[1]),int(m[2])))
    for (x,z),g in G.items():
        if g[0][0]>16*1800: continue
        fr=[(f,q[4]) for f,s in zip(h['frames'],h['snaps']) if f>g[0][0] for q in s if K[q[0]][0]==0 and K[q[0]][1].endswith('moho') and abs(q[1]-x)<40 and abs(q[2]-z)<40]
        if any(b>=100 for _,b in fr): T['stood']+=1; continue
        old=any(K[q[0]][0]==0 and re.search('mex$',K[q[0]][1]) and abs(q[1]-x)<40 and abs(q[2]-z)<40 for s in h['snaps'][-1:] for q in s)
        if not fr:
            dead=any(d[1]==0 and re.search('ac[kav]$',d[2]) and g[0][0]<=d[0]<=g[-1][0]+5400 and (d[3]-x)**2+(d[4]-z)**2<2500**2 for d in D); k='never begun, an advanced constructor fell near' if dead else 'never begun'
        else: k='begun, gone at %d%%'%(25*(max(b for _,b in fr)//25)) if fr[-1][0]<h['frames'][-1]-300 else 'still open at the end'
        T[k]+=1; E.append((v,f'{g[0][0]//1800}:{g[0][0]//30%60:02d}',x,z,len(g),'set-outs',k,f'max {max([b for _,b in fr] or [0]):.0f}%',(fr[-1][0]-fr[0][0])//30 if fr else 0,'s open'))
for k,n in T.most_common(): print(n,k)
for e in E[:16]: print(*e)

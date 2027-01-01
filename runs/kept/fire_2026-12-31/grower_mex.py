"""The grower's extractors: when each fell, to what, how far from its base and how many of our fighters' metal stood within 1,500; and where its metal went 8:00-18:00 by kind finished:
python -P -X utf8 grower_mex.py es_og_1 es_ha_1"""
import os,sys,re,collections; os.chdir('C:/Users/cyphernormie/bar'); sys.path.insert(0,'tools'); import live,sqlite3
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); C=dict(q.execute('select name,cost_m from unitdefs'))
for v in sys.argv[1:]:
    h=live.history('sim/'+v); K=h['kinds']; D=live.track_deaths('sim/'+v); D=D['rows'] if isinstance(D,dict) else D
    first=[(r[1],r[2]) for r in h['snaps'][1] if K[r[0]][0]==0]; bx,bz=first[0]
    X=[d for d in D if d[1]==0 and re.search('mex$|moho$',d[2])]; near=collections.Counter(); print(v,'base',round(bx),round(bz),'extractors gone',len(X))
    for d in X:
        i=max(0,min(range(len(h['frames'])),key=lambda j:abs(h['frames'][j]-d[0]))-1)
        a=sum(C.get(K[r[0]][1],0) for r in h['snaps'][i] if K[r[0]][0] in(0,1,2,3) and not re.search('com$|c[kva]$|nano|mex|moho|win$|sol',K[r[0]][1]) and (r[1]-d[3])**2+(r[2]-d[4])**2<1500**2 and C.get(K[r[0]][1],0)>0)
        if 6*1800<=d[0]<=20*1800: print(f' {d[0]//1800}:{d[0]//30%60:02d} {d[2]} {round(((d[3]-bx)**2+(d[4]-bz)**2)**.5)} from base, killer t{d[6]} {d[7]}, ours near {a:.0f}')
    L=open(f'runs/sim/{v}/g00/infolog.txt',encoding='utf8',errors='replace').read(); S=collections.Counter()
    for m in re.finditer(r'\[ANV\] built (\S+) t=(\d+)s',L):
        if 480<=int(m[2])<1080: S[m[1]]+=C.get(m[1],0)
    print('  metal finished 8:00-18:00:',[(k,round(c)) for k,c in S.most_common(11)],'all',round(sum(S.values())))

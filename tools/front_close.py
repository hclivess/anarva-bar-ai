"""The front's forecast against what fell: at each look for an attack (`[ANV-RAIDP] ... none ... front(...)`) the part of each front's stake
told lost even with our fighters there (stake x (1 - their share of it held)), against the worth of that player's buildings that fell in the
next `h` seconds. In worth (metal and energy / 58), a player and a look; to compare with `held=`, which is the change in that same share.

python -P -X utf8 tools/front_close.py <from minute> <to minute> <run,run> [h seconds, 300]"""
import sys,re,bisect,collections; sys.path.insert(0,'tools')
import numpy as np, watch, sqlite3
a,b=(int(x)*1800 for x in sys.argv[1:3]); H=int(sys.argv[4]) if len(sys.argv)>4 else 300
W={n:m+e/58 for n,m,e in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,cost_e from unitdefs')}
SP={n for n,s in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,speed from unitdefs') if not s}
sh=lambda x,y:x*x/(x*x+y*y) if x*x+y*y>0 else .5
for r in sys.argv[3].split(','):
    D=collections.defaultdict(list)
    for d in watch.track(r)[1]:
        if d[2] and d[4] in SP: D[d[3]].append((d[0],W[d[4]]*d[7]/100))
    F={t:([x[0] for x in sorted(v)],np.cumsum([0]+[x[1] for x in sorted(v)])) for t,v in D.items()}
    T=[];C=[];S=[];held=[];R=[]
    for l in open(f'runs/{r}/g00/infolog.txt',errors='replace'):
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) none: .*@t(\d)',l)
        if not m or not a<=int(m[1])<=b: continue
        fr=re.findall(r'front\(stake=(\d+) comes=(\d+) with=(\d+) left=(\d+)',l)
        if not fr: continue
        fr=[tuple(map(float,x)) for x in fr]; f=int(m[1]); t=int(m[2])
        T.append(sum(s*(1-sh(w,c)) for s,c,w,_ in fr)); S.append(sum(x[0] for x in fr)); C.append(sum(x[1] for x in fr))
        k,cum=F.get(t,([],np.array([0.]))); R.append(cum[bisect.bisect(k,f+H*30)]-cum[bisect.bisect(k,f)])
        q=re.search(r'worth=(\d+)/\d+ fell=\d+ loss=(\d+) held=(\d+)',l); held.append((float(q[3])>float(q[1])-float(q[2])>0) if q else np.nan)
    if T: print(r,'looks',len(T),'| stake of the fronts %.0f, told lost with ours there %.0f, fell in the next %d s %.0f (mean) | fell/told %.3f | of the refused that won their fight, refused by the front alone %.0f%%'%(np.mean(S),np.mean(T),H,np.mean(R),sum(R)/sum(T),100*np.nanmean(held)))

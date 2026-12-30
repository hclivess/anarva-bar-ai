"""Closes a base's "no call" against what happened: for each `[ANV-RAIDP] ... stay|home ...` line (a group of theirs on our ground, and why
nobody was called, or that some were) the raiders that stood within 500 of the place, how many were dead a minute later, the metal of ours
that fell within 900 of it in that minute (buildings and units), and which of our fighters stood within 500.

A replay's lines (`decide` output, one file a player) are closed against the real game with a third argument, the files' pattern.

python -P -X utf8 tools/stay_close.py <from minute> <to minute> <run,run> [pattern]"""
import sys,re,collections,glob; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs(); a,b=int(sys.argv[1])*1800,int(sys.argv[2])*1800
A=collections.defaultdict(list)
for r in sys.argv[3].split(','):
    t=watch.track(r); P=collections.defaultdict(list)
    for uid,u in t[0].items():
        d=D.get(u[2])
        if d and d[4] and not d[5] and not d[2]:
            for s in u[3]: P[s[0]].append((bool(u[0]),uid,s[1],s[2],d[0]))
    ks=np.array(sorted(P)); dead={x[1]:x[0] for x in t[1]}
    last={}; B=[]
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1:
            try: B.append((int(p[0]),[]))
            except ValueError: pass
        elif B and int(p[0])<4 and p[1] in D and D[p[1]][3] and D[p[1]][4] and D[p[1]][1]>0 and int(p[6])==100: B[-1][1].append((float(p[3]),float(p[4]),D[p[1]][1]))
    bk=[x[0] for x in B]
    for l in (l for g in (sorted(glob.glob(sys.argv[4])) if len(sys.argv)>4 else [f'runs/{r}/g00/infolog.txt']) for l in open(g,errors='replace')):
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) (stay|home|kept) n=\d+ at=\((-?\d+),(-?\d+)\) foes=(\d+) near=(\d+) of \d+ now=(\d+)s(.*?)(?:: ([^@]*))? @t(\d)',l)
        if not m or not a<=int(m[1])<=b: continue
        f,x,z=int(m[1]),int(m[3]),int(m[4]); why=(m[9] or '').strip() if m[2]=='stay' else 'called'
        k=(why,m[10],x//600,z//600)
        if f-last.get(k,-9999)<900: continue
        last[k]=f; q=P[ks[min(np.searchsorted(ks,f),len(ks)-1)]]
        E=[p for p in q if not p[0] and np.hypot(p[2]-x,p[3]-z)<500]; U=[p for p in q if p[0] and np.hypot(p[2]-x,p[3]-z)<500]
        if not E: continue
        fell=[0,0]; got=0
        for d in t[1]:
            if f<=d[0]<=f+1800 and np.hypot(d[5]-x,d[6]-z)<900 and d[4] in D:
                w=D[d[4]][0]*min(d[7],100)/100
                if d[2]: fell[bool(D[d[4]][3])]+=w
                else: got+=w
        tow=B[min(np.searchsorted(bk,f),len(B)-1)][1]; tow=sum(np.hypot(c-x,e-z)<=R for c,e,R in tow)
        # the most of ours there at one time until those counted on were due (the call's own walk, `now`), and who was there at all by then
        n0=int(m[7]); by=set(); most=0
        for k in ks[np.searchsorted(ks,f):np.searchsorted(ks,f+n0*30+60)]:
            c={p[1] for p in P[k] if p[0] and np.hypot(p[2]-x,p[3]-z)<500}; by|=c; most=max(most,len(c))
        A[why].append((sum(p[4] for p in E),sum(p[4] for p in U),np.mean([dead.get(p[1],1e9)<=f+1800 for p in E]),fell[0],fell[1],got,int(m[6]),len(U),tow,most,len(by),n0))
for w,v in sorted(A.items(),key=lambda x:-len(x[1])):
    v=np.array(v,float); q=v.mean(0)
    print('%-34s %3d | raiders %4.0f metal, ours there %4.0f (told at hand %.1f, there %.1f; none there %.0f%%) | towers %.1f, most at once by %.0f s %.1f, all who came %.1f | raiders dead in 60 s %.0f%% | a time: units lost %.0f, buildings lost %.0f, killed %.0f'%(w[:34],len(v),q[0],q[1],q[6],q[7],100*(v[:,7]==0).mean(),q[8],q[11],q[9],q[10],100*q[2],q[3],q[4],q[5]))

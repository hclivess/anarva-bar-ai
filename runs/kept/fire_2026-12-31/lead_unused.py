"""The lead on the map against the odds where units die. While our side's fighters outweigh theirs in all (metal of finished mobile armed units, 2 s looks), for each fighter that dies, ours and theirs within 700 of it: the share of the metal that died outnumbered, ours and (mirror) theirs, and the metal traded. Then how much of each side's army stood within 1,500 of a fight. args: runs"""
import sys,collections,math,sqlite3,statistics as st; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed from unitdefs')}
mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not k.endswith('com')
A=collections.Counter(); ro=[];rt=[];inv=[[],[]]
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run); dead={int(d[1]):d[0] for d in D}; snap=collections.defaultdict(lambda:[[],[]])
    for u,v in U.items():
        if mob(v[2]):
            for p in v[3]:
                if p[0]<dead.get(u,1e9): snap[p[0]//60][0 if v[0] else 1].append((p[1],p[2],ud[v[2]][0]))
    G=collections.Counter(); lead=sum(1 for s in snap.values() if sum(c for *_,c in s[0])>sum(c for *_,c in s[1]))
    for d in D:
        if not mob(d[4]): continue
        s=snap.get((d[0]-30)//60)
        if not s: continue
        T=[sum(c for *_,c in s[i]) for i in(0,1)]
        if T[0]<=T[1]: continue
        L=[sum(c for x,z,c in s[i] if math.dist((x,z),(d[5],d[6]))<700) for i in(0,1)]
        F=[sum(c for x,z,c in s[i] if math.dist((x,z),(d[5],d[6]))<1500)/max(T[i],1) for i in(0,1)]
        c=ud[d[4]][0]; me=0 if d[2] else 1; k='ours' if d[2] else 'theirs'
        G[k]+=c; G[k+' few']+=c*(L[me]<L[1-me]); (ro if me==0 else rt).append(L[0]/max(L[1],1))
        inv[0].append(F[0]); inv[1].append(F[1])
    A.update(G); print(f"{run}: we led {100*lead/max(len(snap),1):.0f}% of the game; while leading, fighters lost ours {G['ours']:.0f}, theirs {G['theirs']:.0f}; died outnumbered: ours {100*G['ours few']/max(G['ours'],1):.0f}%, theirs {100*G['theirs few']/max(G['theirs'],1):.0f}%")
print(f"ALL while leading: ours {A['ours']:.0f} theirs {A['theirs']:.0f}; outnumbered ours {100*A['ours few']/A['ours']:.0f}% theirs {100*A['theirs few']/A['theirs']:.0f}%; ours per theirs within 700 where ours die, median {st.median(ro):.2f}, where theirs die {st.median(rt):.2f}; share of the whole army within 1500 of a death, median ours {100*st.median(inv[0]):.0f}% theirs {100*st.median(inv[1]):.0f}%")

# every attack on a strong unit (tier 2 and up, mobile, armed, no aircraft, 400 metal or more, no Commander): hits on it with no gap of 20 s. Who attacks: how many, their metal over its cost, the share by metal
# that outranges it, whether it dies, what the attackers' side loses to it from the start to 5 s after the end. Humans' deep captures (4v4, 1v1), and our real 4v4s: ours on theirs, theirs on ours
import sqlite3,collections,sys,os,numpy as np
sys.path.insert(0,'tools')
d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); d.execute("attach 'file:runs/replays.db?mode=ro' as r")
C={r[0]:r[1:] for r in d.execute('select name,cost_m,range,static,speed,armed,air,tl from unitdefs')}
strong=lambda k:k in C and C[k][0]>=400 and C[k][4] and C[k][3] and not C[k][5] and (C[k][6] or 1)>=2 and not k.endswith('com')
def fights(H,kind,died,kills):
    out=[]
    for v,h in H.items():
        h.sort(); i=0
        while i<len(h):
            j=i
            while j+1<len(h) and h[j+1][0]-h[j][0]<=20: j+=1
            A={x[1] for x in h[i:j+1]}; c=[C[kind[a]] for a in A if a in kind and kind[a] in C and not C[kind[a]][2]]; k=C[kind[v]]
            if c:
                m=sum(x[0] for x in c); s,e=h[i][0],h[j][0]
                lost=sum(C.get(kind.get(u),(0,))[0] for t,u in kills.get(v,()) if s-5<=t<=e+5)
                out.append((e-s,len(c),m/k[0],sum(x[0] for x in c if x[1]>k[1])/m,1 if died.get(v) and died[v]<=e+5 else 0,lost/k[0],k[0]))
            i=j+1
    return out
def show(n,R):
    a=np.array(R); 
    if len(a)<10: print(n,len(a),'too few'); return
    print(f'{n:26} {len(a):5} attacks | dies {100*a[:,4].mean():3.0f}% | attackers {np.median(a[:,1]):.0f}, metal over its cost {np.median(a[:,2]):.1f}, by metal out of its reach {100*a[:,3].mean():.0f}% | alone {100*(a[:,1]==1).mean():.0f}% | lost to it over its cost {a[:,5].mean():.2f}')
    for lo,hi in((0,1),(1,2),(2,4),(4,99)):
        q=a[(a[:,2]>=lo)&(a[:,2]<hi)]
        if len(q)>=10: print(f'      {lo}-{hi}x its cost: {100*len(q)/len(a):3.0f}% of attacks, dies {100*q[:,4].mean():3.0f}%, lost {q[:,5].mean():.2f}')
for fm in('4v4','1v1'):
    R=[]
    for (rid,) in d.execute('select id from r.replays where format=? and id in (select distinct replay_id from d_meta)',(fm,)).fetchall():
        U={u:(k,t,x) for u,k,t,x in d.execute('select u,def,team,died_f from d_unit where replay_id=?',(rid,))}; al=dict(d.execute('select team,ally from r.teams where replay_id=?',(rid,)))
        kills=collections.defaultdict(list)
        for u,ku,f in d.execute('select u,killer_u,died_f from d_unit where replay_id=? and died_f>0 and killer_u is not null',(rid,)): kills[ku].append((f/30,u))
        H=collections.defaultdict(list)
        for s,a,v,g in d.execute('select sec,att_u,vic_u,dmg from d_dmg where replay_id=?',(rid,)):
            if v in U and a in U and strong(U[v][0]) and al.get(U[a][1])!=al.get(U[v][1]): H[v].append((s,a))
        R+=fights(H,{u:x[0] for u,x in U.items()},{u:x[2]/30 for u,x in U.items() if x[2]},kills)
    show('players '+fm,R)
if len(sys.argv)>1:
    import watch
    X={1:[],0:[]}
    for g in sys.argv[1].split(','):
        U,D,*_=watch.track(g); key=lambda i:str(i[0] if isinstance(i,tuple) else i).lstrip('#')
        kind={key(i):v[2] for i,v in U.items()}; side={key(i):bool(v[0]) for i,v in U.items()}; died={}; kills=collections.defaultdict(list)
        for x in D:
            died[str(x[1]).lstrip('#')]=x[0]/30; kills[str(x[7]).lstrip('#')].append((x[0]/30,str(x[1]).lstrip('#')))
        H={1:collections.defaultdict(list),0:collections.defaultdict(list)}
        for t in range(4):
            f=0; p=f'runs/{g}/g00/tape_{t}.txt'
            if not os.path.exists(p): continue
            for l in open(p,encoding='utf8',errors='replace'):
                if l[:2]!='E ': continue
                c=l.split()
                if c[1]=='3': f=int(float(c[2]))
                elif c[1] in('17','9') and int(c[3])>=0:
                    v,a=c[2],c[3]; o=1 if c[1]=='17' else 0
                    if strong(kind.get(v,'')) and side.get(v)!=side.get(a): H[o][v].append((f/30,a))
        for o in(1,0): X[o]+=fights(H[o],kind,died,kills)
    show('ours on theirs',X[1]); show('theirs on ours',X[0])

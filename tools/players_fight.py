"""How the winners of real players' games fight, beside our own games, by one yardstick, 2:00-14:00, every 2 s, mobile ground fighters:
with an enemy fighter or tower within 700, how many of the side's fighters stand within 400 of it, the odds within 700 (towers count),
whether a tower of its own reaches it, and what it does while outnumbered 1.5x without a foe in reach; where the lost metal fell.

python -P -X utf8 tools/players_fight.py <replay id or run> ...        (a replay needs the deep capture; its winners are "the side")"""
import sys,collections,sqlite3; sys.path.insert(0,'tools')
import numpy as np, fights
D=fights.defs()
def fr_run(run):
    import watch
    U,deaths=watch.track(run)[:2]; F=collections.defaultdict(list); DE={(d[1],d[0]//60) for d in deaths}   # by id and time: the engine gives a dead unit's id to a later one
    for u,v in U.items():
        if v[2] in D:
            for s in v[3]:
                if 3600<=s[0]<=25200: F[s[0]//60].append((bool(v[0]),u,v[2],s[1],s[2]))
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)==1: f=int(q[0]) if q[0].isdigit() else f
        elif 3600<=f<=25200 and q[1] in D and D[q[1]][3] and D[q[1]][4] and int(q[6])==100:
            for k in range(5): F[f//60+k].append((int(q[0])<4,-1,q[1],float(q[3]),float(q[4])))   # 150 frames a look
    return F,DE,run
def fr_replay(i):
    d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); r=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
    won={t for t,w in r.execute('select team,won from teams where replay_id=?',(i,)) if w}
    U={u:(n,t in won,done,died) for u,n,t,done,died in d.execute('select u,def,team,done_f,died_f from d_unit where replay_id=?',(i,)) if n in D and D[n][4]}
    F=collections.defaultdict(list); DE={(u,v[3]//60) for u,v in U.items() if v[3]}
    st=[(u,v) for u,v in U.items() if D[v[0]][3]]; at={}
    for u,x,z in d.execute('select u,x,z from d_unit where replay_id=?',(i,)): at[u]=(x,z)
    for f,u,x,z in d.execute('select f,u,x,z from d_pos where replay_id=? and f between 3600 and 25200 and f%60=0',(i,)):
        v=U.get(u)
        if v and not D[v[0]][3] and v[2] is not None and v[2]<=f: F[f//60].append((v[1],u,v[0],x,z))
    for u,v in st:
        if v[2] is None or at.get(u) is None or at[u][0] is None: continue
        for b in range(max(v[2]//60+1,60),min((v[3] or 25200)//60,420)): F[b].append((v[1],-1,v[0],*at[u]))
    m=r.execute('select map,format from replays where id=?',(i,)).fetchone(); return F,DE,'%s %s %s'%(i[:8],*m)
def main():
    for a in sys.argv[1:]:
        F,DE,name=fr_replay(a) if len(a)==32 else fr_run(a); print('==',name)
        for s,w in((True,'winners' if len(a)==32 else 'ours'),(False,'losers' if len(a)==32 else 'BARb')):
            C=collections.Counter(); G=[]; done=set(); al=[]
            for b in range(60,421):
                A=F.get(b,[]); nx={x[1]:x for x in F.get(b+1,[]) if x[1]!=-1}
                o=[x for x in A if x[0]==s and not D[x[2]][2]]; e=[x for x in A if x[0]!=s and not D[x[2]][2]]
                M=[x for x in o if not D[x[2]][3] and not D[x[2]][5]]
                if b%5==0 and len(M)>=8:
                    X=np.array([x[3:5] for x in M]); al.append(np.mean((np.hypot(X[:,None,0]-X[None,:,0],X[:,None,1]-X[None,:,1])<400).sum(1))/len(M))
                if not M or not e: continue
                E=np.array([(x[3],x[4],D[x[2]][0]) for x in e]); O=np.array([(x[3],x[4],D[x[2]][0]) for x in o]); X=np.array([x[3:5] for x in M])
                T=np.array([(x[3],x[4],D[x[2]][1]) for x in o if D[x[2]][3]] or [(-1e9,-1e9,0)])
                for x in M:
                    p=x[3:5]; de=np.hypot(E[:,0]-p[0],E[:,1]-p[1]); q=E[de<700,2].sum()
                    if not q: continue
                    us=O[np.hypot(O[:,0]-p[0],O[:,1]-p[1])<700,2].sum(); C['look']+=1; G.append((np.hypot(X[:,0]-p[0],X[:,1]-p[1])<400).sum())
                    C['tower']+=(np.hypot(T[:,0]-p[0],T[:,1]-p[1])<=T[:,2]).any(); k='out' if us*1.5<q else 'even' if us<q*1.5 else 'strong'; C[k]+=1
                    if ((x[1],b) in DE or (x[1],b+1) in DE) and (x[1],b-1) not in done and (x[1],b) not in done: done.add((x[1],b)); C['lost '+k]+=D[x[2]][0]
                    if k=='out' and de.min()>D[x[2]][1]:
                        y=nx.get(x[1]); j=int(de.argmin())
                        if y: n=np.hypot(E[j,0]-y[3],E[j,1]-y[4]); C['near' if n<de.min()-15 else 'back' if n>de.min()+15 else 'stand']+=1
            n=max(C['look'],1); m=max(C['near']+C['back']+C['stand'],1); L=max(sum(C['lost '+k] for k in('out','even','strong')),1)
            print('  %-8s looks %5d | friends within 400: median %d, top quarter %d; %.0f%% of its fighters together on average | outnumbered %.0f%% stronger %.0f%% | own tower reaches %.0f%% | outnumbered: nearer %.0f%% back %.0f%% stand %.0f%% | lost %d: outnumbered %.0f%% even %.0f%% stronger %.0f%%'%(w,n,np.median(G or [0]),np.percentile(G or [0],75),100*np.mean(al or [0]),100*C['out']/n,100*C['strong']/n,100*C['tower']/n,100*C['near']/m,100*C['back']/m,100*C['stand']/m,L,*[100*C['lost '+k]/L for k in('out','even','strong')]))
main()

"""How players scale energy against us: generators finished before/after the first Advanced Solar and the first Fusion, by kind; share of metal put in each kind by minute."""
import sqlite3, collections, statistics as S, sys, re
sys.path.insert(0,'tools')
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
G={'solar':155,'win':40,'advsol':350,'fus':3350,'afus':9700,'tide':90,'ckfus':3600}
P=collections.defaultdict(list)
for r,t,k,f in c.execute("select replay_id,team,substr(def,4),done_f from d_unit where done_f>0 and substr(def,4) in ('solar','win','advsol','fus','afus','tide','ckfus')"): P[r,t].append((f/1800,k))
last={(r,t):f/1800 for r,t,f in c.execute('select replay_id,team,max(f) from d_res group by 1,2')}
def report(name,Q,end):
    A=[k for k in Q if any(x[1]=='fus' for x in Q[k])]
    q=lambda v:[round(x,1) for x in S.quantiles(v,n=4)] if len(v)>1 else v
    print(name,'players',len(Q),'with a Fusion',len(A))
    ff=[min(x[0] for x in Q[k] if x[1]=='fus') for k in A]; print('  first Fusion min',q(ff))
    af=[min(x[0] for x in Q[k] if x[1]=='advsol') for k in Q if any(x[1]=='advsol' for x in Q[k])]; print('  first Advanced Solar min',q(af),len(af))
    for a in('solar','win','advsol'):
        n=[sum(1 for x in Q[k] if x[1]==a and 0<x[0]-f<=10)/max(min(10,end[k]-f),1)*10 for k,f in zip(A,ff) if end[k]-f>3]
        b=[sum(1 for x in Q[k] if x[1]==a and x[0]<=f) for k,f in zip(A,ff)]
        print(f'  {a:7} before the first Fusion',q(b),'| in the 10 min after it',q(n))
    sec=[sorted(x[0] for x in Q[k] if x[1]=='fus')[1]-f for k,f in zip(A,ff) if sum(x[1]=='fus' for x in Q[k])>1]; print('  second Fusion min after the first',q(sec),len(sec))
report('players',P,last)
O=collections.defaultdict(list); E={}
for run in('v1a254','v1a255','v1a256'):
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV\] built (?:arm|cor|leg)(\w+) t=(\d+)s.*@t(\d)',l)
        if m:
            if m[1] in G: O[run,m[3]].append((int(m[2])/60,m[1]))
            for t in '0123': E[run,t]=int(m[2])/60
report('ours v1a254-256',O,E)

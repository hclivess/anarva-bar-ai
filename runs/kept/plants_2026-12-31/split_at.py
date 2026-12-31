"""How the winning sides of the fully recorded 4v4s had split their metal when what they had finished came to a given total, beside our real games at the same total. python -P -X utf8 split_at.py <run> .."""
import sqlite3,statistics as st,sys,bisect
sys.path.insert(0,'tools'); import watch
D=sqlite3.connect('runs/replays_deep.db'); R=sqlite3.connect('runs/replays.db')
U={r[0]:r[1:] for r in D.execute('select name,cost_m,factory,static,armed,builder,air from unitdefs')}
C=['plants','builders','energy','extractors','fighters','aircraft','armed buildings','other']
def cls(d):
    m,fac,sta,arm,b,air=U[d]
    if fac: return 'plants'
    if b: return 'builders'
    if sta: return 'armed buildings' if arm and 'mex' not in d else 'extractors' if 'mex' in d or 'moho' in d else 'energy' if any(x in d for x in('solar','win','tide','fus','geo')) else 'other'
    return ('aircraft' if air else 'fighters') if arm else 'other'
TOT=(6000,10000,16000,27000,44000)
def split(L):
    L=sorted((f,d) for f,d in L if d in U and not d.endswith('com')); acc=dict.fromkeys(C,0); s=0; o={}; k=0
    for f,d in L:
        while k<len(TOT) and s>=TOT[k]: o[TOT[k]]=(last,{c:100*v/s for c,v in acc.items()}); k+=1
        acc[cls(d)]+=U[d][0]; s+=U[d][0]; last=f/1800
    return o
W=[]
have={r[0] for r in D.execute('select distinct replay_id from d_unit')}
for (rid,) in R.execute("select id from replays where format='4v4'").fetchall():
    win={t for t,w in R.execute('select team,won from teams where replay_id=?',(rid,)) if w}
    if rid in have and len(win)==4: W.append(split([(dn,d) for d,t,dn in D.execute('select def,team,done_f from d_unit where replay_id=?',(rid,)) if t in win and dn and dn>0]))
def ours(run,side):
    U_,Dd=watch.track(run)[:2]; L=[(u[3][0][0],u[2]) for u in U_.values() if bool(u[0])==side and u[3]]
    seen=set()
    nt={str(u[1]) for u in U_.values() if u[0]}; cur=0
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1 and p[0].isdigit(): cur=int(p[0])
        elif len(p)>=7 and int(p[6])>=100 and (p[0] in nt)==side and p[1] in U and U[p[1]][2]+U[p[1]][1]:
            k=(p[1],p[3],p[4])
            if k not in seen: seen.add(k); L.append((cur,p[1]))
    return split(L)
G=[(r+(' us' if s else ' BARb'),ours(r,s)) for r in sys.argv[1:] for s in(True,False)]
print(' '*24,'at ',' '.join(f'{c[:9]:>9}' for c in C))
for T in TOT:
    w=[x[T] for x in W if T in x]
    if w: print(f'{T} winners ({len(w)})'.ljust(24),f'{st.median(x[0] for x in w):4.1f}',' '.join(f'{st.median(x[1][c] for x in w):8.0f}%' for c in C))
    for n,o in G:
        if T in o: print(f'   {n}'.ljust(24),f'{o[T][0]:4.1f}',' '.join(f'{o[T][1][c]:8.0f}%' for c in C))

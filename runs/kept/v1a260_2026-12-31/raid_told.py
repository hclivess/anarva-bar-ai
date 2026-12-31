"""The raid each lab's price counts on (`takes=told/all`) beside what that player's buildings really lost over the same horizon, in metal and energy/70, by 5 minutes. python -P raid_told.py <runs>"""
import sys,re,collections,sqlite3,statistics as S; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,e) for n,m,s,e in c.execute('select name,cost_m,speed,cost_e from unitdefs')}
for run in sys.argv[1:]:
    _,D,last,_=watch.track(run); B=collections.defaultdict(list)
    for f,i,o,tm,k,x,z,b,kid,kk in D:
        if o and k in U and not U[k][1]: B[int(tm)].append((f,(U[k][0]+U[k][2]/70)*float(b or 100)/100))
    R=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-FAC\] f=(\d+) next.*? raid=(-?[\d.]+) far=([\d.]+) takes=([\d.]+)/([\d.]+)',l)
        if not m: continue
        w=re.search(r'@t(\d)',l[-12:]); w=int(w[1]) if w else 0; h=re.search(r' h=(\d+)',l); f=int(m[1]); h=float(h[1]) if h else 700
        if f+h*30>last: continue
        R[f//9000*5].append((float(m[4]),sum(v for g,v in B[w] if f<=g<f+h*30),float(m[5])))
    print(run,{b:f"told {S.mean(x[0] for x in v):.0f} true {S.mean(x[1] for x in v):.0f} of {S.mean(x[2] for x in v):.0f}" for b,v in sorted(R.items())})

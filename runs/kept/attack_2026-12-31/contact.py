"""How a large party meets the enemy: at the first of its members' deaths (contact), the share of its metal within 400/800 of the member nearest the goal, how far back its middle and last quarter are, and by reach (under 350, 350-600, over 600: unit table) how far each kind stands behind the foremost; foes' metal within 900 of the foremost then; how it went in the 60 s after. args: min n, runs"""
import sys,re,math,sqlite3,statistics as st; sys.path.insert(0,'tools')
import watch
N=int(sys.argv[1]); db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,range,speed,armed from unitdefs')}
R=[]
for run in sys.argv[2:]:
    U,D,last,h=watch.track(run); dead={int(d[1]):d for d in D}
    def at(u,f):
        P=U[u][3] if u in U else None
        if not P: return None
        q=min(P,key=lambda x:abs(x[0]-f)); return q if abs(q[0]-f)<200 else None
    foes=[(u,v) for u,v in U.items() if not v[0] and v[2] in ud and ud[v[2]][3] and not v[2].endswith('com')]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-RAIDP\] f=0*(\d+) sent n=(\d+) of \d+ to \((\d+),(\d+)\).* t=(\d+) us=.*units=\[([^\]]*)\]',l)
        if not m or int(m[2])<N: continue
        f0,goal,ids=int(m[1]),(int(m[3]),int(m[4])),[int(x) for x in re.findall(r'\d+',m[6])]
        dd=sorted(dead[u][0] for u in ids if u in dead and f0<dead[u][0]<f0+(int(m[5])+60)*30)
        if not dd: continue
        f=dd[0]-60; P=[(math.dist(q[1:3],goal),q[1:3],U[u][2]) for u in ids if (q:=at(u,f)) and U[u][2] in ud]
        if len(P)<N/2: continue
        P.sort(); lead=P[0]; tot=sum(ud[k][0] for *_,k in P); near=lambda r:sum(ud[k][0] for _,p,k in P if math.dist(p,lead[1])<r)/tot
        back=[p[0]-lead[0] for p in P]
        by=[[p[0]-lead[0] for p in P if a<=ud[p[2]][1]<b] for a,b in((0,350),(350,600),(600,9999))]
        th=sum(ud[v[2]][0] for u,v in foes if (q:=at(u,f)) and math.dist(q[1:3],lead[1])<900)
        R.append((near(400),near(800),back[len(back)//2],back[3*len(back)//4],*[st.median(x) if x else None for x in by],tot,th))
        lost=sum(ud.get(dead[u][5],(0,))[0] for u in ids if u in dead and f<=dead[u][0]<f+1800)
        print(run,f'{f/1800:.1f} n={len(P)} {tot:.0f} metal | within 400 of the foremost {100*near(400):.0f}% 800 {100*near(800):.0f}% | behind it: middle {R[-1][2]:.0f} last quarter {R[-1][3]:.0f} | short/mid/long reach behind', [None if x is None else round(x) for x in R[-1][4:7]],f'| foes near {th:.0f} | lost in 60 s {lost:.0f}')
med=lambda i:st.median([r[i] for r in R if r[i] is not None])
print(len(R),'attacks, median: within 400 %.0f%%, 800 %.0f%%; middle %.0f, last quarter %.0f behind; short/mid/long reach %.0f/%.0f/%.0f behind; ours in all %.0f v foes near %.0f'%(100*med(0),100*med(1),*[med(i) for i in range(2,9)]))

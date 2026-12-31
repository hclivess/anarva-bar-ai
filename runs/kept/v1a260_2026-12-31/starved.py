"""From 20:00: of the metal in tier 1 fighters our plants chose, how much was chosen while a tier 2 or 3 plant of the same player (own), or of any player (side), was paid under 90 % of its draw within a minute. python -I starved.py <runs>"""
import sys,re,collections,sqlite3,statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,int(t or 1)) for n,m,t in c.execute('select name,cost_m,tl from unitdefs')}
for run in sys.argv[1:]:
    L=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-FAC\] f=(\d+) next (\w+) (\w+) v=(\S+)',l); r=re.search(r'rate=m([\d.]+)\(paid=([\d.]+)\)/e([\d.]+)/bp',l)
        if m and r and int(m[1])>=36000 and m[2] in U:
            w=re.search(r'@t(\d)',l[-12:]); L.append((int(m[1]),int(w[1]) if w else 0,m[2],m[3],float(m[4]),float(r[1]),float(r[2])))
    H=[x for x in L if U[x[2]][1]>=2 and x[3]=='fighter']; t1=[x for x in L if U[x[2]][1]==1 and x[3]=='fighter']; tot=sum(U[x[2]][0] for x in t1) or 1
    near=lambda x,own:any(abs(h[0]-x[0])<1800 and h[6]<.9 and (not own or h[1]==x[1]) for h in H)
    have=lambda x:any(abs(h[0]-x[0])<1800 and h[1]==x[1] for h in H)
    print(run,'tier 1 fighters chosen',len(t1),round(tot),'metal | same player has a tier 2/3 plant making fighters',f"{sum(U[x[2]][0] for x in t1 if have(x))/tot:.0%}",'short of metal',f"{sum(U[x[2]][0] for x in t1 if near(x,1))/tot:.0%}",'| any player',f"{sum(U[x[2]][0] for x in t1 if near(x,0))/tot:.0%}",'| paid share, tier 2/3',round(S.median(h[6] for h in H),2),'tier 1',round(S.median(x[6] for x in t1),2))

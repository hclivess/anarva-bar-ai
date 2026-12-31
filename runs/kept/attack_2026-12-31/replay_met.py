"""A recorded game decided again by a version: every party it would send at a seen goal (3 and more), its own metal by its units, against the true metal of theirs within 1200 of the goal then and 45 s on. args: run to version.."""
import re,sys,os,sqlite3,bisect,subprocess,statistics as st
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={n:(m,ar,bu) for n,m,ar,bu in db.execute('select name,cost_m,armed,builder from unitdefs')}
run,to=sys.argv[1:3]; U=watch.track(run)[0]
E=[(ud[u[2]][0],u[3],[p[0] for p in u[3]]) for u in U.values() if not u[0] and u[3] and ud.get(u[2],(0,0,0))[1] and not u[2].endswith('com')]
def there(f,x,z):
    m=0
    for c,P,t in E:
        j=bisect.bisect_right(t,f)-1
        if j>=0 and t[-1]>=f and (P[j][1]-x)**2+(P[j][2]-z)**2<=1440000: m+=c
    return m
for v in sys.argv[3:]:
    R=[]; PS=[subprocess.Popen([os.path.abspath(f'runs/sim/bin/decide_{v}.exe'),f'C:/Users/cyphernormie/bar/runs/{run}/g00','--team',str(t),'--to',to,'--grep','ANV-RAIDP'],cwd=os.environ['TEMP'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL) for t in range(4)]
    for p in PS:
        for l in p.communicate()[0].decode('utf8','replace').splitlines():
            m=re.search(r'f=(\d+) sent n=(\d+) of \d+ to \(([\d.]+),([\d.]+)\) v=\S+ (\w+) .*? us=(\d+) them=(\d+).*units=\[([\d, ]*)\]',l)
            if m and int(m[2])>=3:
                f=int(m[1]); x,z=float(m[3]),float(m[4]); own=sum(ud.get(U[int(i)][2],(0,))[0] for i in m[8].split(',') if i.strip() and int(i) in U); R.append((own,there(f,x,z),there(f+1350,x,z),int(m[6]),int(m[7])))
    n=len(R) or 1; s=lambda i:sum(r[i] for r in R)
    print(run,v,'parties',len(R),'| own metal',round(s(0)/n),'met at the start',round(s(1)/n),'45 s on',round(s(2)/n),'| outmatched there at the start',sum(r[1]>r[0] for r in R),'45 s on',sum(r[2]>r[0] for r in R),'| told us/them',round(st.median(r[3]/max(1,r[4]) for r in R),2) if R else '-')

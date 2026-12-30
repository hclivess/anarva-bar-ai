import sys,re,collections,statistics as st; sys.path.insert(0,'tools')
import watch,fights
K=fights.defs(); R=[]
import sqlite3
_c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
_s={n for n,s,f,b in _c.execute('select name,speed,factory,buildpower from unitdefs') if not s}
STAND=lambda k:k in _s
for run in sys.argv[1:]:
    tr=watch.track(run)
    if not tr: continue
    D=tr[1]; kill=collections.defaultdict(list)
    for d in D:
        b=K.get(d[4])
        if d[2] and b and STAND(d[4]) and str(d[8]).isdigit(): kill[int(d[8])].append((d[0],b[0]))
    done={}
    for l in open('runs/%s/g00/infolog.txt'%run,errors='replace'):
        m=re.search(r'\[ANV-HUNT\] f=(\d+) (left )?(\w+) #(\d+) at .*?(?: n=(\d+)).*parts=\[([^\]]+)\]',l)
        if not m: continue
        f=int(m[1]); rid=int(m[4]); p=[float(x) for x in m[6].split(',')]
        key=(rid,m[2] is None)
        if key in done and f-done[key]<3600: continue
        done[key]=f
        R.append((m[3],m[2] is None,p[3],p[3]*p[5],sum(v for g,v in kill[rid] if f<g<=f+3600),sum(v for g,v in kill[rid] if f<g<=f+9000),int(m[5]) if m[5] else 0,p[0],p[2],p[2]*p[6]))
print('looks',len(R))
B=collections.defaultdict(list)
for r in R: B[r[0],r[1]].append(r)
print('kind, sent?: n | told it would raze (after the razing share) | after the catch share | truly razed in 2 min | in 5 min | raider worth | pack counted')
for k,v in sorted(B.items(),key=lambda x:-sum(r[3] for r in x[1]))[:16]:
    print('%-10s %-5s %4d | %5d | %5d | %5d | %5d | %5d | %5d'%(k[0],k[1],len(v),*[st.mean(r[i] for r in v) for i in(2,3,4,5,7,8)]))
for s in(True,False):
    v=[r for r in R if r[1]==s]
    if v: print('ALL','sent' if s else 'left',len(v),'told %d, after catch share %d, truly 2 min %d, 5 min %d'%tuple(st.mean(r[i] for r in v) for i in(2,3,4,5)))

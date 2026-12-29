"""Closes the record the labs weigh each kind of fighter by (`did=` of `[ANV-FAC]`) with who really killed whom, to 30:00.

`python -P -X utf8 tools/did_close.py [<path start of replays, ending in _>] <run> [<run> ...]`: metal destroyed over metal lost, as
booked by our players together and as the recorder saw it (last hits; deaths with a named killer). With a path start the
record is read from replays of the run (`<start><run>_<team>.txt`) and the truth from the run itself. Only the three
pairings a line names are read, so compare the two ratios, not the sums."""
import re,sqlite3,collections,sys
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
u={n:(m,e) for n,m,e in db.execute('select name,cost_m,cost_e from unitdefs')}
t0=sys.argv.pop(1) if sys.argv[1].endswith('_') else ''
for r in sys.argv[1:]:
    # last record of each (team, ours, theirs)
    B={}
    for l in (x for p in (sorted(__import__('glob').glob(t0+r+'_?.txt')) if t0 else [f'runs/{r}/g00/infolog.txt']) for x in open(p,encoding='utf8',errors='replace')):
        if '[ANV-FAC]' not in l: continue
        f=re.search(r'\[ANV-FAC\] f=(\d+)',l); t=re.search(r'@t(\d)\s*$',l)
        if not f or not t or int(f[1])>=54000: continue
        for q in re.finditer(r'(\w+)=[\d.]+\(n=\d+ r=[\d.]+ did=[\d.]+\[([^\]]*)\]',l):
            for p in q[2].split(','):
                x=re.match(r'(\w+):[\d.]+:([\d.]+):(\d+)/(\d+)@([\d.inf]+)',p)
                if x: B[(int(t[1]),q[1],x[1])]=(int(f[1]),float(x[3]),float(x[4]),float(x[2]),float(x[5]))
    D=watch.track(r)[1]
    K=collections.defaultdict(list)
    for d in D: K[(d[4],str(d[-1]),d[2])].append((d[0],d[3]))
    tot=[0,0,0,0]; per=collections.defaultdict(lambda:[0,0,0,0]); 
    N=collections.Counter((a,b) for _,a,b in B)
    for (t,a,b),(f,des,lost,fac,odds) in B.items():
        if a not in u or b not in u: continue
        v=lambda n:u[n][0]+u[n][1]/60
        tl=sum(v(a) for g,tm in K[(a,b,True)] if g<f and tm==t)     # our a of this team killed by b
        td=sum(v(b) for g,tm in K[(b,a,False)] if g<f)               # their b killed by our a (all teams)
        for z in (tot,per[a]):
            z[0]+=des; z[1]+=lost; z[2]+=td/N[(a,b)]; z[3]+=tl
    print(r,'book destroyed/lost %.0f/%.0f = %.2f | truth (killer named) %.0f/%.0f = %.2f'%(tot[0],tot[1],tot[0]/max(1,tot[1]),tot[2],tot[3],tot[2]/max(1,tot[3])))
    for a,z in sorted(per.items(),key=lambda x:-x[1][3])[:7]: print('   %-13s book %6.0f/%6.0f=%5.2f truth %6.0f/%6.0f=%5.2f'%(a,z[0],z[1],z[0]/max(1,z[1]),z[2],z[3],z[2]/max(1,z[3])))

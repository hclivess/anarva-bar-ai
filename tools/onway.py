"""Where fighters called to a base die: at the place, or short of it, and whether other guns of theirs stood there already when they were
called (true places, from the harness's `live_units_hist.txt`; the call is the `[ANV-HOME] ordered` line, a death within 90 s of it).
A call whose place moved on with its group is measured to where it was first sent.
    python -I -X utf8 tools/onway.py v1a222 v1a223
4v4 only: teams 0-3 are ours."""
import re,sys,sqlite3,collections
D={n:(m,s,b,a,air,sp,rg) for n,m,s,b,a,air,sp,rg in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,static,builder,armed,air,speed,coalesce(range,0) from unitdefs')}
ok=lambda n:n in D and D[n][3] and not D[n][1] and not D[n][2] and not D[n][4]
for r in sys.argv[1:]:
    dead={};O=[]
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        q=re.search(r'\]\[f=(\d+)\]',l)
        m=re.search(r'\[ANV\] lost (\w+) t=\d+s by=\S+ at=\((-?\d+),(-?\d+)\).* u=(\d+)',l)
        if m: dead[m[4]]=(int(q[1]),m[1],int(m[2]),int(m[3]))
        m=re.search(r'ANV-HOME\] f=(\d+) (\d+) ordered to \((-?\d+),(-?\d+)\) units=\[([^\]]*)\]',l)
        if m: O.append((int(m[1]),int(m[3]),int(m[4]),[u.strip() for u in m[5].split(',')]))
    want=collections.defaultdict(list);C=collections.Counter()
    for f,x,z,us in O:
        for u in us:
            d=dead.get(u)
            if d and f<=d[0]<=f+2700 and ok(d[1]): want[f//150].append((x,z,d))
    f=0;rows=[]
    hyp=lambda a,b,c,e:((a-c)**2+(b-e)**2)**.5
    def put():
        for x,z,d in want.get(f//150,()):
            short=hyp(d[2],d[3],x,z)
            if short<=700: C['at the place']+=1; continue
            C['short']+=1
            there=[(n,a,b) for o,n,a,b in rows if not o and hyp(a,b,d[2],d[3])<=D[n][6]+100]
            grp=sum(hyp(a,b,x,z)<=700 for n,a,b in there); own=[t for t in there if hyp(t[1],t[2],x,z)>700]
            tw=any(D[t[0]][1] for t in own)
            C['  short: guns there at the order, not the group called for']+=bool(own)
            C['     of them a tower']+=tw
            C['  short: only the group itself']+=bool(grp and not own)
            C['  short: nobody there yet']+=not there
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1 and p[0].isdigit(): put(); f=int(p[0]); rows=[]
        elif len(p)>6 and p[1] in D and D[p[1]][3] and not D[p[1]][4] and p[6]=='100': rows.append((int(p[0])<4,p[1],int(p[3]),int(p[4])))
    print(r); [print('  ',k,v) for k,v in C.items()]

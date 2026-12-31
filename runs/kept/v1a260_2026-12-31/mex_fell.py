"""At each extractor of ours that fell: fighters' metal near it on both sides 10 s before, and what our whole army did then. args: run from to"""
import sys,sqlite3,collections,bisect,statistics as st
sys.path.insert(0,'tools'); import watch
run,a,b=sys.argv[1],float(sys.argv[2]),float(sys.argv[3])
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
ud={n:(m,ar,bu,co) for n,m,ar,bu,co in db.execute('select name,cost_m,armed,builder,static from unitdefs')}
U,D,last,H=watch.track(run)
F=[(u[0],u[2],u[3],[p[0] for p in u[3]]) for u in U.values() if u[3] and ud.get(u[2],(0,0,0,0))[1] and not u[2].endswith('com') and not ud[u[2]][2]]
def at(f):
    out=[]
    for o,k,P,T in F:
        i=bisect.bisect_right(T,f)-1
        if i>=0 and f-P[i][0]<=150 and T[-1]>=f: out.append((o,k,P[i]))
    return out
for sideours in(True,False):
    ds=[d for d in D if d[2]==sideours and a*1800<=d[0]<b*1800 and ('mex' in d[4] or 'moho' in d[4]) and d[7]>=100]
    R=[];orders=collections.Counter();raid=collections.Counter()
    for d in ds:
        A=at(d[0]-300); near=lambda o,r:sum(ud[k][0] for oo,k,p in A if oo==o and (p[1]-d[5])**2+(p[2]-d[6])**2<=r*r)
        R.append((near(not sideours,900),near(sideours,900),near(sideours,2000),sum(ud[k][0] for oo,k,p in A if oo==sideours)))
    n=len(R) or 1
    print('OURS' if sideours else 'THEIRS','fell',len(ds),'| raiders within 900 (median metal)',st.median(r[0] for r in R) if R else 0,'| defenders within 900: none at',sum(r[1]==0 for r in R),', within 2000: none at',sum(r[2]==0 for r in R),', at least the raiders within 2000 at',sum(r[2]>=r[0]>0 for r in R),'| whole army median',st.median(r[3] for r in R) if R else 0)
# where our army stood, against where our extractors fell
for m in(8,10,12,14,16,18):
    A=[(k,p) for o,k,p in at(m*1800) if o]; tot=sum(ud[k][0] for k,p in A)
    g=collections.Counter()
    for k,p in A: g[(int(p[1]//1536),int(p[2]//1536))]+=ud[k][0]
    e=collections.Counter()
    for d in D:
        if d[2] and 'mex' in d[4] and m*1800<=d[0]<(m+2)*1800: e[(int(d[5]//1536),int(d[6]//1536))]+=1
    o=collections.Counter()
    for k,p in A: o[{10:'move',20:'attack',25:'guard',0:'none',16:'fight'}.get(p[4],p[4])]+=ud[k][0]
    print(m,'army',tot,'squares(1536)',[(k,v) for k,v in g.most_common(5)],'| fell next 2 min',dict(e),'| orders %',{k:round(100*v/max(1,tot)) for k,v in o.most_common(4)})

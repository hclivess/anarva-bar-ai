"""At each minute: our army, theirs, and for their plants what stood there: fighters within 1500, towers within 900 (metal); and what of theirs could be there by
the time ours walk (all within ours' median distance). args: from to runs"""
import sys,re,bisect,sqlite3,statistics as st
sys.path.insert(0,'tools'); import watch
a,b=int(sys.argv[1]),int(sys.argv[2]); db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
ud={n:(m,ar,bu,s) for n,m,ar,bu,s in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
PL=re.compile(r'(lab|vp|ap|hp|sy|gant)$')
for run in sys.argv[3:]:
    U,D,last,H=watch.track(run); B={}; f=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4: f=int(re.search(r'\d+',l)[0]); B[f]=[]
        elif int(c[0])>3 and float(c[6])>=100: B[f].append((c[1],float(c[3]),float(c[4])))
    G=[(u[0],ud[u[2]][0],u[2],u[3],[p[0] for p in u[3]]) for u in U.values() if u[3] and ud.get(u[2],(0,0,0))[1] and not u[2].endswith('com')]
    for m in range(a,b+1):
        f=m*1800; s=B[max(x for x in B if x<=f)]; O=[];E=[]
        for o,c,k,P,T in G:
            j=bisect.bisect_right(T,f)-1
            if j>=0 and T[-1]>=f: (O if o else E).append((c,P[j][1],P[j][2]))
        tw=[(ud[k][0],x,z) for k,x,z in s if ud.get(k,(0,0))[1] and not ud[k][3] and not k.endswith('com')]
        pl=[(k,x,z) for k,x,z in s if PL.search(k)]
        near=lambda S,x,z,r:sum(c for c,X,Z in S if (X-x)**2+(Z-z)**2<=r*r)
        R=sorted((near(E,x,z,1500)+near(tw,x,z,900),near(E,x,z,1500),near(tw,x,z,900),round(st.median(((X-x)**2+(Z-z)**2)**.5 for _,X,Z in O)),k) for k,x,z in pl) if O else []
        if R: print(run,m,'ours',round(sum(c for c,_,_ in O)),'theirs',round(sum(c for c,_,_ in E)),'| plants',len(R),'| weakest: fighters',round(R[0][1]),'towers',round(R[0][2]),R[0][4],'way',R[0][3],'| middle plant',round(R[len(R)//2][0]))

"""Constructors that fell, both sides: how many, metal, by period, killers; ours: how far from the nearest fighter of ours and whether the killer's group had been there 20 s before; share of all made. args: runs"""
import re,sys,sqlite3,bisect,collections,statistics as st
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={n:(m,ar,bu,s or 0) for n,m,ar,bu,s in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
con=lambda k:k in ud and ud[k][2] and ud[k][3]>0 and not k.endswith('com') and not re.search('rez|necro|rectr',k)
rez=lambda k:bool(re.search('rezbot|necro|rectr',k))
for run in sys.argv[1:]:
    U,D,last,H=watch.track(run)
    for name,is_ in(('constructors',con),('rezbots',rez)):
        made=[sum(1 for u in U.values() if u[0]==o and is_(u[2])) for o in(True,False)]
        q=[[d for d in D if d[2]==o and is_(d[4]) and d[7]>=100] for o in(True,False)]
        per=lambda x:[sum(a*1800<=d[0]<b*1800 for d in x) for a,b in((0,5),(5,10),(10,15),(15,20),(20,30),(30,99))]
        print(run,name,'made',made,'fell',[len(x) for x in q],'metal',[round(sum(ud[d[4]][0] for d in x)) for x in q],'| ours at 0-5-10-15-20-30:',per(q[0]),'theirs',per(q[1]))
        if name=='constructors':
            F=[(u[0],u[3],[p[0] for p in u[3]]) for u in U.values() if u[3] and u[2] in ud and ud[u[2]][1] and not ud[u[2]][2] and not u[2].endswith('com')]
            def near(o,f,x,z,r):
                n=0
                for O,P,T in F:
                    if O!=o: continue
                    j=bisect.bisect_right(T,f)-1
                    if j>=0 and T[-1]>=f and (P[j][1]-x)**2+(P[j][2]-z)**2<=r*r: n+=1
                return n
            alone=[near(True,d[0]-150,d[5],d[6],800)==0 for d in q[0]]; was=[near(False,d[0]-600,d[5],d[6],1200)>0 for d in q[0]]
            od=collections.Counter()
            for d in q[0]:
                u=U.get(d[1]); 
                if u and u[3]: od[{10:'walking',0:'standing',40:'repairing',90:'reclaiming',25:'helping'}.get(u[3][-1][4],'building' if u[3][-1][4]<0 else u[3][-1][4])]+=1
            print('   ours: no fighter of ours within 800:',sum(alone),'| foes within 1200 already 20 s before:',sum(was),'| doing',od.most_common(5),'| killers',collections.Counter(d[9] for d in q[0]).most_common(5))

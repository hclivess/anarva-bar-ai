"""What the economy had and lost by 6, 8 and 10 minutes, the side and its grower: extractors and constructors standing, those that fell, where our fighters were ordered (share of their
metal-seconds 3:00-10:00 on a move, an attack, idle): python -P -X utf8 early_eco.py sim/a sim/b"""
import os,sys,re,sqlite3,collections; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import live,watch
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,air,speed from unitdefs")}
mex=lambda k:bool(re.search('mex|moho|mext',k)); con=lambda k:k in U and U[k][3] and not U[k][1] and not re.search('com$|rectr|necro|rezbot',k)
for run in sys.argv[1:]:
    h=live.history(run); K=h['kinds']; D=live.track_deaths(run); D=D['rows'] if isinstance(D,dict) else D; o=[]
    for m in (4,6,8,10):
        i=min(range(len(h['frames'])),key=lambda j:abs(h['frames'][j]-m*1800)); c=collections.Counter()
        for r in h['snaps'][i]:
            t,k=K[r[0]][:2]
            if t<4 and r[4]>=100:
                for n,f in(('mex',mex),('con',con)):
                    if f(k): c[n]+=1; c[n+'0']+=t==0
        L=[r for r in D if r[1]<4 and r[0]<=m*1800]
        o.append(f"{m}: mex {c['mex']}({c['mex0']}) con {c['con']}({c['con0']}) fell mex {sum(mex(r[2]) for r in L)}({sum(mex(r[2]) and r[1]==0 for r in L)}) con {sum(con(r[2]) for r in L)}({sum(con(r[2]) and r[1]==0 for r in L)})")
    print(run,' | '.join(o))

"""How much of their fighters' lost health does each side get back? `python -P -X utf8 tools/mend_close.py <run> [<to minute>]`

Finished fighters alone, to 20:00 unless told: a building or unit going up gains health too, and counted with them v1a235 read as
1,190 metal repaired against 87,836. Ours' trips to a repairer (`[ANV-MEND]`) are closed below: how each ended, and the seconds it
took against the seconds it was told."""
import re, glob
import sys,sqlite3,collections,math,statistics as st
sys.path.insert(0,'tools')
import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in c.execute("select name,cost_m,armed,builder,static,air,range,speed,hp from unitdefs")}
def fi(n): u=U.get(n); return bool(u and u[1] and not u[2] and not u[3] and not u[4])
run=sys.argv[1]; TO=float(sys.argv[2]) if len(sys.argv)>2 else 20.0
for run in (run,):
    units,deaths,_=watch.track(run)[:3]; dead={d[1]:d[0] for d in deaths}
    for side in (True,False):
        heal=0;dmg=0;hurt=0;back=0;died=0;rate=[];kinds=collections.Counter();D=[]
        turr=[(rows[0][1],rows[0][2]) for u,(o,t,n,rows) in units.items() if o==side and rows and ('nano' in n)]
        for uid,(o,t,n,rows) in units.items():
            if o!=side or not fi(n): continue
            v=U[n][0]; full=False; low=None
            for a,b in zip(rows,rows[1:]):
                if b[0]>TO*1800: break
                if a[3]>=99: full=True
                if not full: continue      # still being built
                d=b[3]-a[3]
                if d>0:
                    heal+=v*d/100; rate.append(d/100*U[n][7]/max((b[0]-a[0])/30,.1)); kinds[n]+=v*d/100
                elif d<0: dmg-=v*d/100
                if low is None and b[3]<50: low=b[0]; hurt+=1
                elif low is not None and b[3]>80: back+=1; low=None
        print(run,'OURS' if side else 'THEIRS','fighters to %g:00:'%TO,' health lost (metal)',round(dmg),'given back',round(heal),'| fell under half',hurt,'back over 80%',back,'| hp/s when healing median',round(st.median(rate)) if rate else None,'p90',round(sorted(rate)[int(len(rate)*.9)]) if rate else None,'|',kinds.most_common(4))
    S={};end=collections.Counter();took=[];told=[]
    for p in sorted(glob.glob(f'runs/{run}/g00/infolog.txt')):
        for l in open(p,encoding='utf8',errors='replace'):
            if '[ANV-MEND]' not in l: continue
            m=re.search(r'f=(\d+) #(\d+) \S+ hp=[\d.]+ to #\d+ \w+ walk=(\d+) secs=(\d+)',l)
            if m: S[m[2]]=(int(m[1]),int(m[3])+int(m[4])); continue
            m=re.search(r'f=(\d+) #(\d+) over: ([a-z ]+) hp=',l)
            if m and m[2] in S:
                f,w=S.pop(m[2]); end[m[3]]+=1
                if m[3]=='whole': took.append((int(m[1])-f)/30); told.append(w)
    print(run,'our trips to a repairer:',dict(end),'still out',len(S),'| whole: took median',round(st.median(took)) if took else None,'s, told',round(st.median(told)) if told else None,'s')

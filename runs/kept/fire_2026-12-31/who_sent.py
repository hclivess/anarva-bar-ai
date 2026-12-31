"""Our mobile units that died beside their buildings (fight_where.py: within 1,200 more than twice as much of theirs as of ours) or elsewhere, by the part of the code that gave their last order that wasn't an aim, a step in a fight (micro) or a pull-back; >60s: given over a minute before. Orders from `decide --orders` with the game's own code. args: folder_of_orders to_minute run:commit.."""
import sys,sqlite3,collections,bisect,re,subprocess
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
to=float(sys.argv[2])*1800; A=[collections.defaultdict(lambda:[0,0]) for _ in(0,1)]; src={}
def fn(c,at):
    f,n=at.split(':'); k=(c,f)
    if k not in src: src[k]=subprocess.run(['git','show',f'{c}:core-rs/src/brain/{f}'],capture_output=True).stdout.decode('utf8','replace').split('\n')
    for i in range(min(int(n),len(src[k]))-1,-1,-1):
        m=re.match(r'\s{0,4}(?:pub(?:\([a-z]+\))? )?fn (\w+)',src[k][i])
        if m: return m[1]
    return at
for rc in sys.argv[3:]:
    run,c=rc.split(':'); U,D,last,H=watch.track(run); snaps=[]
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            if q[0].strip().isdigit(): snaps.append((int(q[0]),[]))
        elif snaps:
            k=q[1] if q[1] in ud else q[2]
            if k in ud and not ud[k][3]: snaps[-1][1].append((int(q[0])<4,float(q[3]),float(q[4]),ud[k][0]))
    F=[s[0] for s in snaps]; S=collections.defaultdict(list)
    for t in range(4):
        for l in open(f'{sys.argv[1]}/{run}_{t}.txt',encoding='utf8',errors='replace'):
            m=re.match(r'\[f=0*(-?\d+)\] (\d+) (\d+) (.*?)~(\S+)(?: \^(\S+))? @(\S*)',l)
            if m: S[int(m[3])].append((int(m[1]),int(m[2]),m[5],m[7]))
    for d in D:
        if not d[2] or d[4] not in ud or not ud[d[4]][3] or not ud[d[4]][1] or ud[d[4]][2] or d[4].endswith('com') or d[7]<100 or d[0]>=to: continue
        j=bisect.bisect_right(F,d[0])-1; N=[x for x in (snaps[j][1] if j>=0 else []) if (x[1]-d[5])**2+(x[2]-d[6])**2<1440000]
        o=sum(x[3] for x in N if x[0]); t=sum(x[3] for x in N if not x[0]); s=0 if t>2*o and t>0 else 1
        L=[r for r in S.get(d[1],[]) if r[0]<=d[0] and r[1]!=45 and 'game.rs' not in r[2]]
        L=[r for r in L if fn(c,r[2]) not in('micro','mend_send','safety')]
        k=fn(c,L[-1][2])+(' >60s' if d[0]-L[-1][0]>1800 else '') if L else 'no order found'
        A[s][k][0]+=1; A[s][k][1]+=ud[d[4]][0]
for s in(0,1):
    n=sum(x[1] for x in A[s].values()); print(('BESIDE THEIRS','ELSEWHERE')[s],f'{n:.0f} metal of fighters:',', '.join(f'{k} {x[0]} ({100*x[1]/n:.0f}%)' for k,x in sorted(A[s].items(),key=lambda y:-y[1][1])[:14]))

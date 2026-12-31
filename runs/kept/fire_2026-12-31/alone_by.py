"""Our fighters that died with fewer of ours than of theirs within 700 (metal of fighters, 2 s looks), by the part of the code that sent them (the fight's own orders left out) and how long ago it was given; `near` = ours within 2,000 then. args: <orders folder> <from> <to minute> <run> <commit>"""
import sys,re,collections,math,bisect,sqlite3,statistics as st; sys.path.insert(0,'tools'); import watch
O,a,b,run=sys.argv[1],float(sys.argv[2])*1800,float(sys.argv[3])*1800,sys.argv[4]
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed from unitdefs')}
U,D,last,h=watch.track(run); mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not k.endswith('com')
dead={int(d[1]):d[0] for d in D}; snap=collections.defaultdict(lambda:[[],[]])
for u,v in U.items():
    if mob(v[2]):
        for p in v[3]:
            if p[0]<dead.get(u,1e9): snap[p[0]//60][0 if v[0] else 1].append((p[1],p[2],ud[v[2]][0]))
import subprocess
C=sys.argv[5]; src={}
def fn(at):
    f,n=at.split(':')
    if f not in src: src[f]=subprocess.run(['git','show',f'{C}:core-rs/src/brain/{f}'],capture_output=True).stdout.decode('utf8','replace').split('\n')
    for i in range(min(int(n),len(src[f]))-1,-1,-1):
        m=re.match(r'\s{0,4}(?:pub(?:\([a-z]+\))? )?fn (\w+)',src[f][i])
        if m: return m[1]
    return at
FIGHT={'game.rs:2809','micro','aim_unit','fire_at','dodge_step','strafe'}
S=collections.defaultdict(list)
for t in range(4):
    for l in open(f'{O}/{run}_{t}.txt',encoding='utf8',errors='replace'):
        m=re.match(r'\[f=0*(-?\d+)\] (\d+) (\d+) (.*?)~(\S+)(?: \^(\S+))? @(\S*)',l)
        if m: S[int(m[3])].append((int(m[1]),fn(m[5]),m[7]))
R=collections.defaultdict(lambda:[0,0,[],[],[],[]]); tot=0;few=0
for d in D:
    if not d[2] or not mob(d[4]) or not a<=d[0]<b: continue
    s=snap.get((d[0]-30)//60)
    if not s: continue
    w=lambda i,r:sum(c for x,z,c in s[i] if math.dist((x,z),(d[5],d[6]))<r)
    c=ud[d[4]][0]; tot+=c; o,e=w(0,700),w(1,700)
    if o>=e: continue
    few+=c; q=[x for x in S[int(d[1])] if x[0]<=d[0] and x[1] not in FIGHT]
    k=(q[-1][1]+' '+q[-1][2].split('.')[-1]) if q else 'none'; r=R[k]; r[0]+=1; r[1]+=c; r[2].append(o); r[3].append(e); r[4].append(w(0,2000))
    if q: r[5].append((d[0]-q[-1][0])/30)
print(f'fighter metal lost {tot}, of it outnumbered {few}')
for k,r in sorted(R.items(),key=lambda x:-x[1][1])[:13]: print(f'{k}: {r[0]} units {r[1]} metal; medians ours {st.median(r[2]):.0f} v {st.median(r[3]):.0f}, ours within 2000 {st.median(r[4]):.0f}; order given {st.median(r[5]) if r[5] else 0:.0f} s before')

# what ours between 700 and 2,000 from those deaths were doing: who sent them last, and whether they moved in the 4 s round it, went nearer in the 10 s after, or had someone in reach
B=collections.Counter();M=collections.Counter();rng={r[0]:r[1] for r in db.execute('select name,range from unitdefs')}
for d in D:
    if not d[2] or not mob(d[4]) or not a<=d[0]<b: continue
    s=snap.get((d[0]-30)//60)
    if not s: continue
    w=lambda i,r:sum(c for x,z,c in s[i] if math.dist((x,z),(d[5],d[6]))<r)
    if w(0,700)>=w(1,700): continue
    for u,v in U.items():
        if not v[0] or not mob(v[2]) or dead.get(u,1e9)<=d[0]: continue
        P=v[3]; i=bisect.bisect_left(P,d[0],key=lambda p:p[0])
        if i<1 or i>=len(P): continue
        r=math.dist(P[i][1:3],(d[5],d[6]))
        if not 700<=r<2000: continue
        c=ud[v[2]][0]; j=min(i+5,len(P)-1); q=[x for x in S[u] if x[0]<=d[0] and x[1] not in FIGHT]
        B[(q[-1][1] if q else 'none')]+=c
        near=any(math.dist((x,z),P[i][1:3])<=rng[v[2]] for x,z,_ in s[1])
        M['firing' if near else 'came nearer' if math.dist(P[j][1:3],(d[5],d[6]))<r-100 else 'stood' if math.dist(P[i-1][1:3],P[j][1:3])<60 else 'went elsewhere']+=c
T=sum(M.values()); print('ours 700-2000 off:',{k:f'{100*v/T:.0f}%' for k,v in M.most_common()},'| sent last by',{k:f'{100*v/T:.0f}%' for k,v in B.most_common(8)})

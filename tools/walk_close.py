"""Close every builder's walk forecast against the walk it made (CLAUDE.md, central thesis).

The Brain times a walk by its length over the ground's pieces (`Coarse::length`, `walk_secs`). Here each build order of a
memory game's truth.txt is paired with the builder's own places (`bpos`, once a second) until it stands still beside the
site, and the real seconds are set against two forecasts of the same walk: `pieces` (what the Brain uses) and `fine` (the
16-elmo field, the longest look there is). Pieces far from real with fine near it: the pieces' length is wrong. Both short
of real: what the length leaves out (turning, speeding up, buildings in the way). Neither knows our own buildings here.

Found by it (sims nBp_0-3, 2026-12-22): every walk went over the middles of 256-elmo blocks and read 3-5 s too long;
`walk_tests` in ground.rs holds that off.

    python -I tools/walk_close.py runs/sim/nBp_0 [runs/sim/nBp_1 ...]

Needs truth.txt with bpos rows (memory games since 2026-12-22) and `cargo build --release --example ground_check`.
"""
import sys,collections,subprocess,math,os,tempfile
sys.stdout.reconfigure(encoding='utf-8',errors='replace')
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# the newest build of the check: gate.py builds into target/tools3, a plain cargo build into target
EXES=[e for e in (os.path.join(ROOT,'core-rs',*d,'release','examples','ground_check.exe') for d in (('target',),('target','tools3'))) if os.path.exists(e)]
TAPE=os.path.join(ROOT,'runs','v1a68','g00')   # the gate's tape: the ground of the memory games
GAMES=[g for g in sys.argv[1:] if os.path.exists(f'{g}/g00/truth.txt') and any(l.startswith('bpos') for l in open(f'{g}/g00/truth.txt'))]
if not GAMES or not EXES:
    print('nothing to close: '+('no game with bpos rows in its truth.txt' if not GAMES else 'ground_check is not built')); sys.exit(0)
EXE=max(EXES,key=os.path.getmtime)
W=[]
for g in GAMES:
    pos=collections.defaultdict(list); orders=collections.defaultdict(list)
    for l in open(f'{g}/g00/truth.txt'):
        p=l.split()
        if p[0]=='bpos': pos[p[3]].append((int(p[1]),float(p[5]),float(p[6]),float(p[7]),p[4]))
        elif p[0]=='order': orders[p[3]].append((int(p[1]),p[5],p[6:]))
    for u,os_ in orders.items():
        ps=pos.get(u)
        if not ps: continue
        for i,(f,cmd,a) in enumerate(os_):
            if cmd.isdigit() or len(a)<3: continue
            try: x,z=float(a[0]),float(a[2])
            except ValueError: continue
            end=next((q[0] for q in os_[i+1:] if q[0]>f),10**9)
            bef=[q for q in ps if q[0]<=f]; aft=[q for q in ps if f<q[0]<=end]
            if not bef or f-bef[-1][0]>30 or not aft: continue
            # where it stood at the order: between the two samples round it
            q0,q1=bef[-1],aft[0]; k=(f-q0[0])/(q1[0]-q0[0]); P=(q0[1]+(q1[1]-q0[1])*k,q0[2]+(q1[2]-q0[2])*k)
            W.append((q0[4],P,(x,z),q0[3],f,aft,math.hypot(q1[1]-q0[1],q1[2]-q0[2])))
fd,fn=tempfile.mkstemp(suffix='.txt'); os.close(fd)
try:
    open(fn,'w').write('\n'.join(f'{w[0]} {w[1][0]:.0f} {w[1][1]:.0f} {w[2][0]:.0f} {w[2][1]:.0f}' for w in W))
    out=subprocess.run([EXE,TAPE,'--walks',fn],capture_output=True,text=True).stdout
finally:
    os.remove(fn)
DROP=collections.Counter()
R=collections.defaultdict(list)
for l in out.splitlines():
    n,pc,fi,reach,sp,turn=map(float,l.split()); w=W[int(n)]
    d0=math.dist(w[1],w[2])
    if d0<=reach+30: DROP['starts in reach']+=1; continue
    if sp<=0 or pc<0 or fi<0: DROP['no way']+=1; continue
    # arrived: the first second it then stands through (under 1 elmo) with the place near; the walk ends where it stands
    t=None; A=w[5]; stop=None
    for i in range(len(A)-1):
        if math.dist(A[i][1:3],A[i+1][1:3])<1 and math.dist(A[i][1:3],w[2])<=reach+100:
            stop=math.dist(A[i][1:3],w[2]); pv=A[i-1] if i else (w[4],*w[1]); mv=math.dist(pv[1:3],A[i][1:3])
            # the last second's share spent moving, at its speed
            t=(pv[0]-w[4])/30+min(mv/sp,(A[i][0]-pv[0])/30); break
    if t is None or t<=0: DROP['never stood near it before the next order']+=1; continue
    reach=stop
    # how far the hull stands off the line to the place (Spring heading: x=sin, z=cos)
    off=abs((math.atan2(w[2][0]-w[1][0],w[2][1]-w[1][1])-w[3]+math.pi)%(2*math.pi)-math.pi)
    R[w[0]].append(((max(pc,d0)-reach)/sp,(max(fi,d0)-reach)/sp,t,math.degrees(off),turn,w[6]/sp))
for k,v in sorted(R.items()):
    if len(v)<4: continue
    print(k,len(v),'walks, turn',v[0][4],'deg/s')
    for lo,hi in((0,5),(5,10),(10,20),(20,999)):
        c=[r for r in v if lo<=r[2]<hi]
        if len(c)<4: continue
        m=lambda x:sorted(x)[len(x)//2]
        print(f'   real {lo}-{hi}s n={len(c):3d}: pieces/real {m([r[0]/r[2] for r in c]):.2f}  fine/real {m([r[1]/r[2] for r in c]):.2f}  real-pieces {m([r[2]-r[0] for r in c]):+.1f}s  real-fine {m([r[2]-r[1] for r in c]):+.1f}s  within 20%: pieces {sum(abs(r[0]/r[2]-1)<=.2 for r in c)/len(c):.0%} fine {sum(abs(r[1]/r[2]-1)<=.2 for r in c)/len(c):.0%}')
    for lo,hi in((0,45),(45,120),(120,181)):
        c=[r for r in v if lo<=r[3]<hi]
        if len(c)>3: print(f'   hull {lo}-{hi} deg off: n={len(c)} real-fine median {sorted(r[2]-r[1] for r in c)[len(c)//2]:+.1f}s')
print(dict(DROP))

# How many units one shot of ours hits and what it deals in all, beside its paper damage: the hits on the decision tapes (ours on theirs), those of one shooter,
# weapon and frame taken as one shot's. Shots that hit nobody leave no line: the sum is of shots that landed at all. Usage: splash_truth.py <run> [run...]
import re,sys,collections,glob,sqlite3
sys.path.insert(0,'tools'); import academy,live,watch,real_fire
U=academy.units(); P={}
for u,d in U.items():
    for k,w in (d.get('weapondefs') or {}).items():
        if isinstance(w,dict): P[f'{u}_{k}'.lower()]=(academy.num((w.get('damage') or {}).get('default')),academy.num(w.get('areaofeffect'))/2,academy.shot_type(w))
S=collections.defaultdict(lambda:[0,0,0.0,collections.Counter()])
for run in sys.argv[1:]:
    units,*_=watch.track(run); kind={i:k for i,(ours,_,k,_) in units.items() if ours and not isinstance(i,tuple)}
    for p in glob.glob(f'runs/{run}/g00/tape_[0-9]*.txt'):
        names,got=real_fire.hits(open(p,encoding='utf8',errors='replace'))
        shots=collections.defaultdict(list); first={}
        for f,who,dmg,w in got:
            # (the engine lands a blast on those farther out some frames later: hits up to 10 frames after a shot's first are its own)
            if who not in kind: continue
            if f-first.get((who,w),-99)>10: first[who,w]=f
            shots[first[who,w],who,w].append(dmg)
        for (f,who,w),ds in shots.items():
            s=S[kind[who],names.get(w,'?').lstrip('s')]; s[0]+=1; s[1]+=len(ds); s[2]+=sum(ds); s[3][min(len(ds),6)]+=1
print('blast weapons: shots that landed, units hit by each, damage of each against the paper damage')
for (k,w),(n,h,d,c) in sorted(S.items(),key=lambda x:-x[1][2]):
    q=P.get(w)
    if n>=100 and q and q[1]>=40 and q[0]>0: print(f'  {live.hum(k):20} {q[2]:20} blast {q[1]:4.0f}  shots {n:6} units hit {h/n:4.2f}  deals {d/n/q[0]:4.2f} of paper  one hit only {c[1]/n:4.0%}')

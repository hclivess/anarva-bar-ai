"""What the winners of real players' 4v4s finished beside our own games, up to a minute: metal by role, a team of four, and the ground
fighters by kind and by reach. Ours and theirs come from the recorder's and the capture's finished units, by the same roles.

python -P -X utf8 tools/mix.py [--to 14] [run ...]"""
import sys,sqlite3,collections; sys.path.insert(0,'tools')
import numpy as np, fights
D=fights.defs(); a=[x for x in sys.argv[1:]]; TO=14
if '--to' in a: i=a.index('--to'); TO=int(a[i+1]); del a[i:i+2]
d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); r=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
def role(n):
    m,rg,fly,st,arm,bld,tier=D[n]
    return ('tower' if arm else 'other building') if st else 'builder' if bld else 'aircraft' if fly else 'scout <60' if arm and m<60 else 'fighter' if arm else 'other unit'
def tell(name,L):
    T=collections.Counter(); K=collections.Counter(); N=collections.Counter()
    for n in L:
        T[role(n)]+=D[n][0]
        if role(n)=='fighter': K[n]+=D[n][0]; N[n]+=1
    f=max(sum(K.values()),1); rg=[(D[n][1],K[n]) for n in K]; av=sum(x*y for x,y in rg)/f
    print('%-22s'%name,' '.join('%s %d'%(k,T[k]) for k in('fighter','scout <60','aircraft','tower','builder')),'| mean fighter %d metal, reach %d, reach>=500 %.0f%%, tier 2 %.0f%%'%(f/max(sum(N.values()),1),av,100*sum(y for x,y in rg if x>=500)/f,100*sum(K[n] for n in K if D[n][6]>=2)/f))
    print('      ',', '.join('%s %d×%d'%(k,N[k],D[k][0]) for k,_ in K.most_common(9)),'|',len(K),'kinds')
for i, in d.execute("select replay_id from d_meta where status='done'").fetchall():
    x=r.execute('select format,map,minutes from replays where id=?',(i,)).fetchone()
    if not x or x[0]!='4v4' or x[2]<TO: continue
    for w,s in((1,'W'),(0,'L')):
        ts=[t for t, in r.execute('select team from teams where replay_id=? and won=?',(i,w))]
        if ts: tell(s+' '+i[:4]+' '+x[1][:14],[n for n, in d.execute('select def from d_unit where replay_id=? and done_f>30 and done_f<=? and team in(%s)'%','.join(map(str,ts)),(i,TO*1800)) if n in D])
import watch
for run in a:
    U=watch.track(run)[0]
    for s,w in((True,'OURS'),(False,'BARb')):
        tell(w+' '+run,[v[2] for v in U.values() if v[0]==s and v[2] in D and v[3] and v[3][0][0]<=TO*1800])

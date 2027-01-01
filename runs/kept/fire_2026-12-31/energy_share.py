# what share of their true energy stood at each of our attacks' targets, and where it was thickest: python -P -X utf8 energy_share.py <run> [tidal]
import sys,re,collections; sys.path.insert(0,'tools'); import live
run=sys.argv[1]; tide=float(sys.argv[2]) if len(sys.argv)>2 else 15.0
E={'win':10.5,'tide':tide,'solar':20,'advsol':80,'fus':750,'ckfus':750,'uwfus':850,'afus':3000,'geo':300,'ageo':1250}
H=live.history(run); K=H['kinds']
def at(f):
    i=min(range(len(H['frames'])),key=lambda i:abs(H['frames'][i]-f))
    return [(r[1],r[2],E[K[r[0]][1][3:]],K[r[0]][2]) for r in H['snaps'][i] if K[r[0]][0]>=4 and K[r[0]][1][3:] in E and r[4]>=100]
def near(L,x,z,r=700): return [b for b in L if (b[0]-x)**2+(b[1]-z)**2<=r*r]
S=lambda L:sum(b[2] for b in L)
L=open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace').read()
print('time target n | share of their energy within 700 of it | the thickest place then')
for f,n,x,z,k in re.findall(r'\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to \((-?\d+),(-?\d+)\) v=\S+ (\w+)',L):
    f=int(f); A=at(f)
    if not A or f<12000: continue
    b=max(A,key=lambda b:S(near(A,b[0],b[1]))); bn=near(A,b[0],b[1])
    print(f'{f//1800}:{f//30%60:02d} {live.hum(k)} n={n} | {100*S(near(A,int(x),int(z)))/S(A):.0f}% of {S(A):.0f} | {100*S(bn)/S(A):.0f}% at {b[0]},{b[1]}',dict(collections.Counter(c[3] for c in bn).most_common(3)))
for m in (15,20,25,30,35,40):
    A=at(m*1800); c=collections.Counter()
    for b in A: c[b[3]]+=b[2]
    print(m,'min their energy',round(S(A)),{k:f'{100*v/S(A):.0f}%' for k,v in c.most_common(5)})

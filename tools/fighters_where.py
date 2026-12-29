"""Where each side's ground fighters are, every 30 s from 5:00 to 15:00: how far out (0 our start, 1 theirs), how many stand alone or with
five of theirs within 500, how many stand still, and the orders they are on (10 move, 20 attack, 25 guard, 16 fight, 0 none).

python -P -X utf8 tools/fighters_where.py <run,run>"""
import sys,math,bisect,collections; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs(); T=27000
def at(tr,ks,f):
    i=bisect.bisect_right(ks,f)-1
    return tr[i] if i>=0 and f-tr[i][0]<=150 else None
A={True:[],False:[]}; O={True:collections.Counter(),False:collections.Counter()}; G={True:[],False:[]}
for r in sys.argv[1].split(','):
    u,ds=watch.track(r)[:2]; K={k:[q[0] for q in v[3]] for k,v in u.items()}
    arm={s:[(k,v) for k,v in u.items() if v[0]==s and v[2] in D and D[v[2]][4] and not D[v[2]][3] and not D[v[2]][2] and not D[v[2]][5]] for s in (True,False)}
    st={}
    for s in (True,False):
        q=[v[3][0] for v in u.values() if v[0]==s and v[3] and v[3][0][0]<300]; st[s]=np.mean([(p[1],p[2]) for p in q],0)
    ax=st[False]-st[True]; L=np.hypot(*ax); ax/=L; per=np.array([-ax[1],ax[0]])
    for f in range(9000,T,900):
        for s in (True,False):
            P=[(p,k) for k,v in arm[s] for p in [at(v[3],K[k],f)] if p]
            if len(P)<6: continue
            xy=np.array([(p[1],p[2]) for p,k in P])-st[True]; out=xy@ax/L; side=xy@per
            if not s: out=1-out
            for p,k in P: O[s][str(p[4])]+=1
            A[s]+=list(out)
            # share of fighters with 0,1-2,3+ friends within 500; widest gap along the front between the forward half of them
            d=np.hypot(xy[:,None,0]-xy[None,:,0],xy[:,None,1]-xy[None,:,1]); n=(d<500).sum(1)-1
            still=np.mean([p2 is not None and math.hypot(p2[1]-p[1],p2[2]-p[2])<40 for p,k in P for p2 in [at(u[k][3],K[k],f+300)]])
            G[s].append((len(P),np.mean(n==0),np.mean(n>=5),still,np.median(out),np.percentile(out,75)-np.percentile(out,25)))
for s in (True,False):
    g=np.array(G[s]); print('OURS  ' if s else 'THEIRS','fighters %.0f | alone (none within 500) %.0f%%, with 5+ %.0f%% | standing still 10 s %.0f%% | how far out median %.2f, middle half spread over %.2f of the way'%tuple(np.r_[np.median(g[:,0]),100*g[:,1].mean(),100*g[:,2].mean(),100*g[:,3].mean(),g[:,4].mean(),g[:,5].mean()]), '| orders',[(k,round(100*n/sum(O[s].values()))) for k,n in O[s].most_common(6)])

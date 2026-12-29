# where damage goes: health lost and won back by each side's units (metal-worth = cost x health share), by class; died or lived
import sys,collections; sys.path.insert(0,'tools')
import hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800
A=collections.defaultdict(lambda:[0.]*5) # hurt, healed, dead cost, hurt of those that died, seconds hurt(cost-weighted)
def cls(k):
    d=D[k]
    if d[2]: return 'tower' if d[4] else 'building'
    if d[0]>2000 and 'com' in k: return 'commander'
    if d[3]: return 'aircraft'
    return ('fighter <150' if d[0]<150 else 'fighter 150-400' if d[0]<400 else 'fighter 400+') if d[4] else 'constructor'
for g in sys.argv[2].split(','):
    try: u,ds,last,gone=hands_track.track(g)
    except Exception: continue
    dead={x[1]:x for x in ds if x[0]<=T0}
    for i,v in u.items():
        if v[2] not in D or D[v[2]].building or not v[3] or v[3][0][0]>T0: continue
        m=D[v[2]][0]; a=A[(bool(v[0]),cls(v[2]))]; hp=None; h=0.
        full=False
        for q in v[3]:
            if q[0]>T0: break
            p=q[3]
            if p is None: continue
            if hp is not None:
                if p<hp: h+=(hp-p)/100*m; full=True
                elif p>hp and full: a[1]+=(p-hp)/100*m
            hp=p
        if i in dead:
            if dead[i][7]: h+=(hp or 0)/100*m; a[2]+=m
            a[3]+=h
        a[0]+=h
for s in (True,False):
    n=[sum(v[k] for (x,_),v in A.items() if x==s) for k in range(4)]
    print('OURS (hurt by them)' if s else 'THEIRS (hurt by us)','hurt %d healed %d (%.0f%%) died %d (%.0f%% of the hurt) | hurt on units that lived %.0f%%'%(n[0],n[1],100*n[1]/n[0],n[2],100*n[2]/n[0],100*(1-n[3]/n[0])))
    for (x,c),v in sorted(A.items(),key=lambda z:-z[1][0]):
        if x==s and v[0]>500: print('   %-16s share of hurt %3.0f%%  healed %3.0f%%  died/hurt %3.0f%%'%(c,100*v[0]/n[0],100*v[1]/v[0],100*v[2]/v[0]))

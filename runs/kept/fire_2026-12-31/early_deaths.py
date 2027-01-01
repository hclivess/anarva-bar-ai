"""Who killed what up to a minute, plain metal: for each side, metal lost by class of the dead x class of the killer, finished things only; and where our fighters died (nearest finished building: whose, how far). args: <minute> runs"""
import sys,collections,math; sys.path.insert(0,'tools'); import watch,live,indicators as I
F=live.deffacts(); m=float(sys.argv[1]); N=len(sys.argv)-2; T=collections.defaultdict(float); W=collections.defaultdict(float); K=collections.Counter(); X=collections.Counter()
c=lambda k:(('Commander' if k[3:6]=='com' else I.cls(k,F[k])) if k in F else 'unseen')
for run in sys.argv[2:]:
    H=live.history(run); fr=H['frames']; import bisect
    for r in live.track_deaths(run):
        f,t,d,x,z,b,kt,kd=r
        if f>m*1800 or b<100 or d not in F: continue
        s='ours' if t<4 else 'BARb'; kd=kd.lstrip('~'); kc=c(kd); own=kt is not None and (kt<4)==(t<4)
        if own: continue
        T[s,c(d),kc]+=F[d]['cost']/N
        if s=='ours' and c(d)=='fighters': K[kd]+=F[d]['cost']/N
        if c(d)=='extractors': X[s,kd]+=1
        if c(d)=='fighters':
            S=H['snaps'][bisect.bisect_left(fr,f)-1]; best=(1e9,'-')
            for k,a,e,hp,bb in S:
                kk=H['kinds'][k]
                if kk[1] in F and F[kk[1]]['static'] and bb>=100: best=min(best,(math.hypot(a-x,e-z),'their own side' if (int(kk[0])<4)==(t<4) else 'the enemy'))
            W[s,best[1] if best[0]<900 else 'open ground']+=F[d]['cost']/N
for s in('ours','BARb'):
    print(s,'lost a game',round(sum(v for k,v in T.items() if k[0]==s)),{f'{a} by {b}':round(v) for (q,a,b),v in sorted(T.items(),key=lambda e:-e[1]) if q==s and v>60}); print('  fighters died near buildings of',{k[1]:round(v) for k,v in W.items() if k[0]==s})
nm=live.hum; print('killers of our fighters',{nm(k):round(v) for k,v in K.most_common(9)}); print('extractors lost to',{(s,nm(k)):v for (s,k),v in X.most_common(12)})

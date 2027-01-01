"""Where is a hunted raider when the hunters would be there? For each `[ANV-HUNT] … n= … t= met=` line (first per player and raider in 30 s, raider alive at the end of t, t 8-60 s): its true distance then from (a) where it was told to be met, (b) its true place at the order, (c) the building of ours nearest to it at the order, (d) the second nearest, (e) its place led by its last 4 s of walk; medians, and the share within 400. args: runs"""
import sys,re,math,bisect,collections,statistics as st; sys.path.insert(0,'tools'); import watch,live
F=live.deffacts(); R=collections.defaultdict(list); same=[0,0]
for r in sys.argv[1:]:
    U,D,last,h=watch.track(r); dead={x[1]:x[0] for x in D}; H=live.history(r); fr=H['frames']; seen={}
    def at(u,f):
        v=U[u]; P=v[3]; i=bisect.bisect_right([p[0] for p in P],f)-1
        return (P[i][1],P[i][2]) if i>=0 and dead.get(u,1e9)>f else None
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-HUNT\] f=(\d+) (\w+) #(\d+) at \((-?\d+),(-?\d+)\) n=(\d+) .*? t=(\S+) .*?met=(-?\d+),(-?\d+)',l)
        if not m: continue
        f,e,t=int(m[1]),int(m[3]),float(m[7]); w=l.rstrip()[-3:]; told=(int(m[8]),int(m[9])); pos=(int(m[4]),int(m[5]))
        if e not in U or f-seen.get((w,e),-9999)<900 or not 8<=t<=60: continue
        seen[w,e]=f; a=at(e,f); z=at(e,f+int(t*30)); b=at(e,f-120)
        if not a or not z or F.get(U[e][2],{'air':1})['air']: continue
        same[0]+=math.dist(told,pos)<50; same[1]+=1
        S=H['snaps'][max(0,bisect.bisect_right(fr,f)-1)]
        B=sorted((math.dist(a,(x,y)),x,y) for k,x,y,hp,bb in S if int(H['kinds'][k][0])<4 and H['kinds'][k][1] in F and F[H['kinds'][k][1]]['static'])[:2]
        C={'a told':told,'b where it is':a}
        if len(B)>1: C['c our nearest building']=B[0][1:]; C['d second nearest']=B[1][1:]
        if b: C['e led by its walk']=(a[0]+(a[0]-b[0])*min(t/4,5),a[1]+(a[1]-b[1])*min(t/4,5))
        for k,p in C.items(): R[k].append(math.dist(p,z))
        R['best of c and d'].append(min(math.dist(C.get('c our nearest building',a),z),math.dist(C.get('d second nearest',a),z)))
print('told to be met where it is',same)
for k in sorted(R): print(k,len(R[k]),'median',round(st.median(R[k])),'within 400',f"{100*sum(x<400 for x in R[k])/len(R[k]):.0f}%")

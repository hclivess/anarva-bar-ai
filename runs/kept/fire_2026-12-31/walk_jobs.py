# The growing player's builders, walk by walk (a job picked again for the same place is one job): how each ended, the way walked for it, and what
# came in its place. `<a> <b> <run>...` minutes
import sys,re,collections,bisect,numpy as np; sys.path.insert(0,'tools'); import watch
a,b=int(sys.argv[1])*1800,int(sys.argv[2])*1800
T=collections.Counter(); W=collections.Counter(); N=collections.Counter(); ex=[]
for run in sys.argv[3:]:
    U,D,last,_=watch.track(run)
    t=open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace').read()
    J=collections.defaultdict(list)
    for m in re.finditer(r'\[ANV-PICK\] f=(\d+) u=(\d+) [^\n]*?\| (\w+):(\w+)@(\d+),(\d+) v=(-?[\d.]+)',t):
        x=(int(m[1]),m[3],m[4],int(m[5]),int(m[6]),float(m[7])); L=J[int(m[2])]
        if L and abs(L[-1][3]-x[3])+abs(L[-1][4]-x[4])<300 and L[-1][1]==x[1]: continue
        if x[5]>0: L.append(x)
    for u,L in J.items():
        if u not in U or U[u][1]!=0: continue
        rows=U[u][3]; F=[r[0] for r in rows]
        for i,(f,role,k,x,z,v) in enumerate(L):
            if not a<=f<b: continue
            end=L[i+1][0] if i+1<len(L) else F[-1]
            s=rows[bisect.bisect_left(F,f):bisect.bisect_left(F,end)+1]
            if not s: continue
            way=sum(((p[1]-q[1])**2+(p[2]-q[2])**2)**.5 for p,q in zip(s,s[1:]))
            there=min(((r[1]-x)**2+(r[2]-z)**2)**.5 for r in s)<350
            how='there' if there else 'never told (next pick within 10 s)' if end-f<300 else 'died/left' if i+1==len(L) else 'other job on the way'
            T[(role,how)]+=1; W[(role,how)]+=way
            if how.startswith('other'):
                n=L[i+1]; N[(role,n[1])]+=1; ex.append((way,run[-4:],u,U[u][2],f'{f//1800}:{f%1800//30:02d}',k,v,'->',f'{n[0]//1800}:{n[0]%1800//30:02d}',n[2],n[5]))
al=sum(W.values())
for k,v in sorted(W.items(),key=lambda x:-x[1])[:12]: print(f'{k[0]:8} {k[1]:36} jobs {T[k]:4}  way {100*v/al:3.0f}%')
print('in place of:',dict(N.most_common(8)))
for e in sorted(ex,reverse=True)[:8]: print(round(e[0]),*e[1:])
# why: the log's lines about the builder from 3 s before the new pick to the pick
if '--why' in sys.argv or True:
    R=collections.Counter(); E={}
    for e in ex:
        run='sim/es_'+e[1]; u=e[2]; m,s=e[8].split(':'); f=int(m)*1800+int(s)*30
        if run not in E:
            E[run]=collections.defaultdict(list)
            for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
                q=re.search(r'\[(ANV-?\w*)\] f=(\d+)(.*)',l)
                if q and q[1] not in('ANV-BELOW','ANV-DECIDE','ANV-EHOLD','ANV-PRIO','ANV-COMMAND','ANV-PICK'):
                    for w in set(re.findall(r'(?:u=|#)(\d+)',q[3][:160])): E[run][int(w)].append((int(q[2]),q[1],q[3]))
        L=[x for x in E[run][u] if f-150<=x[0]<=f+40]
        keys={re.sub(r'[-\d.,]+','N',x[1][4:]+' '+x[2].split('|')[0])[:95] for x in L}
        for k in keys or {'(nothing logged)'}: R[k]+=1
    print(len(ex),'dropped on the way')
    for k,n in R.most_common(16): print(n,k)

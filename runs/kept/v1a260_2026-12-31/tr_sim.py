"""Practice 4v4s by version: fighters each side of ours finished, tier 2 and 3 share, anti-air, and the record the labs read. python -I tr_sim.py <seeds> <versions>"""
import sys,re,glob,collections,sqlite3,statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,tl) for n,m,s,b,a,tl in c.execute('select name,cost_m,speed,builder,armed,tl from unitdefs')}
AA={'armjeth','armrl','armsam','armaak','armyork','corcrash','corsent','coraak','corah','armah','cormist'}
for s in sys.argv[1].split(','):
    for v in sys.argv[2:]:
        G=collections.defaultdict(collections.Counter); K=collections.Counter(); did=[]
        for p in glob.glob(f'runs/sim/es_{v}_{s}/g00/infolog*.txt'):
            for l in open(p,encoding='utf8',errors='replace'):
                m=re.search(r'\[ANV\] built (\w+) t=(\d+)s',l)
                if m and m[1] in U and U[m[1]][1] and U[m[1]][3] and not U[m[1]][2]:
                    k=m[1]; b=int(m[2])//300*5; G[b][int(U[k][4] or 1)]+=U[k][0]; G[b]['aa']+=U[k][0]*(k in AA); K[k]+=1
                m=re.search(r'\[ANV-FAC\] f=(\d+) next',l)
                if m and int(m[1])>=18000: did+=[(float(d),k) for k,d in re.findall(r'(\w+)=-?[\d.]+\(n=[^()]*? did=([\d.]+)\[',l)]
        d=sorted(x for x,_ in did); q=lambda a:d[int(a*(len(d)-1))] if d else 0
        by=collections.defaultdict(list); [by[k].append(x) for x,k in did]
        print(s,v,{b:f"{sum(g[i] for i in(1,2,3)):.0f}, T2+ {(g[2]+g[3])/max(sum(g[i] for i in(1,2,3)),1):.0%}, AA {g['aa']/max(sum(g[i] for i in(1,2,3)),1):.0%}" for b,g in sorted(G.items())},'| did 10/50/90 %',q(.1),q(.5),q(.9),'| made',dict(K.most_common(7)),'| did by kind',{k:round(S.median(x),2) for k,x in sorted(by.items(),key=lambda x:-len(x[1]))[:9]})

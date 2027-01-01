"""How the growing player puts its energy up: per minute stores and incomes; generators begun/finished/lost; turbine rows. python how_built.py ha_1 qb_1"""
import re,sys,collections
sys.path.insert(0,'tools')
import live
E=('armwin','armsolar','armadvsol','armfus','armmakr','armmoho')
for g in sys.argv[1:]:
    L=open(f'runs/sim/es_{g}/g00/infolog.txt',encoding='utf8',errors='replace').read(); print('==',g)
    r=[]
    for m in re.finditer(r'stats f=(\d+) dead=\S+ team=0 ([^\n]*)',L):
        v=dict(re.findall(r'(\w+)=([\d./-]+)',m[2])); mi=int(m[1])//1800
        if mi%2==0 and mi>=6: r.append(f"{mi}: m {float(v['m_inc']):.0f} e {float(v['e_inc']):.0f} stores {v['m'].split('/')[0]}/{v['e'].split('/')[0]}")
    print('  ',' | '.join(r))
    D=live.track_deaths(f'sim/es_{g}'); D=D['rows'] if isinstance(D,dict) else D
    lost=collections.defaultdict(list)
    for x in D:
        if x[1]==0 and x[2] in E+('armck','armack','armalab','armnanotc'): lost[x[2]].append(round(x[0]/1800,1))
    print('   lost:',{k[3:]:(len(v),v[:14]) for k,v in lost.items()})
    h=live.history(f'sim/es_{g}'); kinds=h['kinds']
    for mi in(8,12,16,19):
        fr=[i for i,f in enumerate(h['frames']) if f<=mi*1800]
        if not fr: continue
        R=[(x[1],x[2],x[4]) for x in h['snaps'][fr[-1]] if kinds[x[0]][0]==0 and kinds[x[0]][1]=='armwin']
        done=[p for p in R if p[2]>=100]; un=len(R)-len(done); left=set(range(len(R))); sizes=[]
        while left:
            q=[left.pop()]; n=0
            while q:
                a=q.pop(); n+=1
                for b in [b for b in left if abs(R[a][0]-R[b][0])<=64 and abs(R[a][1]-R[b][1])<=64]: left.discard(b); q.append(b)
            sizes.append(n)
        other=collections.Counter(kinds[x[0]][1][3:] for x in h['snaps'][fr[-1]] if kinds[x[0]][0]==0 and kinds[x[0]][1] in E and x[4]<100)
        print(f'   {mi}:00 turbines standing {len(done)}, unfinished {un}, groups {sorted(sizes,reverse=True)[:12]} | all unfinished {dict(other)}')

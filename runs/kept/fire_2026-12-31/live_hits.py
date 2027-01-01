"""The owner's own running or last match (read only): what their kinds did to our one player by the AI's log: our losses by killer's kind (`[ANV-LOST]`/destroyed lines), which of their long guns (900+) are known and where, and what we answered. arg: infolog"""
import sys,re,collections,sqlite3
L=sys.argv[1]; tag=collections.Counter(); db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); rg={r[0]:(r[1],r[2]) for r in db.execute('select name,range,cost_m from unitdefs')}
seen=collections.defaultdict(list); why=collections.defaultdict(collections.Counter); last=0
for l in open(L,encoding='utf8',errors='replace'):
    m=re.search(r'\[(ANV-[A-Z]+)\] f=(\d+) ?(.*)',l)
    if not m: continue
    tag[m[1]]+=1; f=int(m[2]); last=f
    if m[1]=='ANV-HUNT':
        q=re.match(r'left (\w+) #(\d+) at \((\d+),(\d+)\) (no free|no win)',m[3])
        if q and rg.get(q[1],(0,0))[0]>=900: seen[q[1]].append((f,q[2],int(q[3]),int(q[4]))); why[q[1]][q[5]]+=1
print('last minute',round(last/1800,1),[x for x in tag.most_common(60) if x[0] in('ANV-DEAD','ANV-LOST','ANV-KILLED','ANV-RAIDP','ANV-HUNT','ANV-BOMB','ANV-HITB','ANV-RESCUE')])
for k,v in seen.items(): print(k,rg[k],'ids',len({x[1] for x in v}),f'{v[0][0]/1800:.1f}-{v[-1][0]/1800:.1f} min, last at',v[-1][2:],dict(why[k]))

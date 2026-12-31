"""What our advanced constructors do with their lives to 20:00: seconds by order (from one order to the next), upgrades ordered and finished, deaths. python -I adv_time.py <run dir>"""
import re,sys,glob,collections
tot=collections.Counter(); n=0; up=collections.Counter(); lives=0; dead=0; first=[]
for p in sorted(glob.glob(sys.argv[1]+'/infolog*.txt')):
    G=collections.defaultdict(list); born={}; die={}; end=36000
    for l in open(p,encoding='utf8',errors='replace'):
        m=re.search(r'\[(ANV-\w+)\] f=(\d+) (?:.*?\b)?u=(\d+) (.*)',l)
        if m and int(m[2])<=36000:
            if m[1]=='ANV-GO': k=m[4].split('@')[0][3:]; G[m[3]].append((int(m[2]),k))
            elif m[1] in('ANV-HELP','ANV-JOIN','ANV-GUARD','ANV-HOLD','ANV-RESCUE','ANV-MEND','ANV-NOWORK','ANV-EAT','ANV-OLD','ANV-RECLAIM','ANV-TAKE'): G[m[3]].append((int(m[2]),m[1][4:]))
    for l in open(p,encoding='utf8',errors='replace'):
        pass
    for u,q in G.items():
        if not any(k=='moho' or k in('fus','afus','ckfus','mmkr') for f,k in q): continue
        n+=1; q.sort(); first.append(q[0][0]//30)
        for a,b in zip(q,q[1:]+[(min(q[-1][0]+2700,end),'')]): tot[a[1]]+=(b[0]-a[0])/30
        up['ordered']+=len({i for i,(f,k) in enumerate(q) if k=='moho'})
s=sum(tot.values()); print(sys.argv[1],'advanced constructors with an order for tier 2',n,'upgrade orders',up['ordered'],'| share of time:',', '.join(f'{k} {v/s:.0%}' for k,v in tot.most_common(12)),'| mean seconds each',round(s/max(n,1)))

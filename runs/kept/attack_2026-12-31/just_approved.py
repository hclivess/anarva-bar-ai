"""Parties of 3 and more at a seen goal, by the value they were sent at: did those only just approved still pay? (sent line and closing line paired by player, count and forecast) args: runs"""
import re,sys
R=[];miss=0
for run in sys.argv[1:]:
    S=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        t=re.search(r'@t(\d)\s*$',l); t=t[1] if t else '0'
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to \S+ v=(-?[\d.]+) (\w+) .*?worth=(-?[\d.]+)/(-?[\d.]+).*?held=(-?[\d.]+)',l)
        if m: S.append((t,int(m[2]),float(m[6]),float(m[3]),float(m[5]),float(m[7]),int(m[1]),m[4])); continue
        m=re.search(r'\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?[\d.]+) loss=(-?[\d.]+) spot=known: took=(-?[\d.]+) lost=(-?[\d.]+)',l)
        if not m or int(m[2])<3: continue
        q=[s for s in S if s[0]==t and s[1]==int(m[2]) and abs(s[2]-float(m[3]))<=1.5]
        if not q: miss+=1; continue
        s=q[-1]; S.remove(s); R.append((s[3],int(m[2]),s[4],float(m[4]),float(m[5]),float(m[6]),s[5],(int(m[1])-s[6])/30,s[7],s[6]/1800))
R.sort(); n=len(R); print('paired',n,'unpaired',miss)
for i in range(5):
    q=R[i*n//5:(i+1)*n//5]
    if q: s=lambda j:sum(r[j] for r in q); print(f'v {q[0][0]:.2f} to {q[-1][0]:.2f}: parties {len(q)}, units each {s(1)/len(q):.0f}, told after the cut {s(2):.0f}, took {s(4):.0f}, lost {s(5):.0f}, charged for what they leave {s(6):.0f}, out {s(7)/len(q):.0f} s, took nothing {sum(r[4]<=0 for r in q)}')

def kind(k):
    for a,b in((r'com$','Commander'),(r'moho|mex','extractor'),(r'(lab|vp|ap|hp|sy|gant|gantuw)$','factory'),(r'fus|geo','reactor/geo'),(r'solar|advsol|win$|tide','solar/wind'),(r'nanotc','constr turret'),(r'makr|mmkr|conv','converter'),(r'rad$|jam|estor|mstor','radar/storage')):
        if re.search(a,k): return b
    return 'other'
G={}
for r in R: G.setdefault(kind(r[8]),[]).append(r)
for k,q in sorted(G.items(),key=lambda x:-len(x[1])):
    s=lambda j:sum(r[j] for r in q); e=[r for r in q if r[9]<20]; print(f'{k}: parties {len(q)}, units each {s(1)/len(q):.0f}, took {s(4):.0f} lost {s(5):.0f} = {s(4)/max(1,s(5)):.1f} | before 20 min: {len(e)}, took {sum(r[4] for r in e):.0f} lost {sum(r[5] for r in e):.0f} | took nothing {sum(r[4]<=0 for r in q)}')
print('reactors, each:',[(r[8],r[1],round(r[9]),round(r[4]),round(r[5])) for r in sorted(G.get('reactor/geo',[]),key=lambda r:-r[4])])

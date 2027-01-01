"""How long the grower's energy store stood full (97 %), 8:00-20:00, and what the forecast said then: python thrown.py ha_1 ..."""
import re,sys
mm=lambda f:f'{f//1800}:{f//30%60:02d}'
for g in sys.argv[1:]:
    L=open(f'runs/sim/es_{g}/g00/infolog.txt',encoding='utf8',errors='replace').read(); R=[]
    for m in re.finditer(r'\[ANV-SIM\] f=(\d+) m=([\d.]+)/([\d.]+) e=([\d.]+)/([\d.]+) make=([\d.]+)/([\d.]+)[^\n]*?conv=([\d.]+)/',L):
        v=[float(x) for x in m.groups()[1:]]; R.append((int(m[1]),*v))
    R=[r for r in R if 14400<=r[0]<=36000]; full=[r for r in R if r[3]>=.97*r[4]]; step=5
    both=[r for r in full if r[1]>=.97*r[2]]
    P=[(int(a),float(b)) for a,b in re.findall(r'\[ANV-PICK\] f=(\d+) [^\n]*?convert:arm\w+@\S+ v=\S+ t=\d+\[over=([\d.]+)',L)]
    first=full[0][0] if full else None
    seen=next((f for f,o in P if first and f>=first),None)
    print(g,f'| full {len(full)} of {len(R)} looks (every 5 s), metal full too {len(both)} | first full {mm(first) if first else "-"}, next converter weighed {mm(seen) if seen else "-"} | by minutes', ' '.join(f"{a}-{a+2}:{sum(a*1800<=r[0]<(a+2)*1800 for r in full)}" for a in range(8,20,2)),'| metal under 5 % of store while full',sum(r[1]<.05*r[2] for r in full),'| income when full, mean',round(sum(r[6] for r in full)/max(1,len(full))),'converters',round(sum(r[7] for r in full)/max(1,len(full))))

"""Price of metal told in the picks against the true store, by 5 minutes, a player. python -I metal_price.py <run>"""
import re,sys,collections,statistics as S
P=collections.defaultdict(list); H=collections.defaultdict(list); C=collections.defaultdict(list)
for l in open(f'runs/{sys.argv[1]}/g00/infolog.txt',encoding='utf8',errors='replace'):
    t=re.search(r'@t(\d)',l[-12:]); t=t[1] if t else '0'
    m=re.search(r'\[ANV-PICK\] f=(\d+).*? pM=([\d.]+)\[bind=([\d.]+)/\S+ next=([\d.]+)/\S+ cut=([\d.]+)\] pE=([\d.]+)',l)
    if m: P[int(m[1])//9000].append((float(m[2]),float(m[3]),float(m[5]),float(m[6])))
    m=re.search(r'\[HARNESS\] stats f=(\d+).*?team=([0-3]).*? m=(-?[\d.]+)/(-?[\d.]+) e=(-?[\d.]+)/(-?[\d.]+).*?bp=(\S+) bp_used=(\S+)',l)
    if m and '-' not in(m[7],m[8]) and float(m[4])>0 and float(m[6])>0: H[int(m[1])//9000].append((float(m[3])/float(m[4]),float(m[5])/float(m[6]),float(m[8])/max(float(m[7]),1)))
for k in sorted(P):
    if k<8: h=H[k]; p=P[k]; print(f"{k*5:3} min: pM median {S.median(x[0] for x in p):.2f}, at 1.00 {sum(x[0]<=1.001 for x in p)/len(p):.0%}, bind {S.median(x[1] for x in p):.2f} cut {S.median(x[2] for x in p):.1f} pE {S.median(x[3] for x in p):.3f} | true: metal store {S.median(x[0] for x in h):.0%} full, under 5 % in {sum(x[0]<.05 for x in h)/len(h):.0%}; energy {S.median(x[1] for x in h):.0%}, under 5 % in {sum(x[1]<.05 for x in h)/len(h):.0%}; build power used {S.median(x[2] for x in h):.0%}")

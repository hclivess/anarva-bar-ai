"""Closes what we believe of the enemy's army against what it was: metal a second they put into it (`pace` of `[ANV-SIDE]`) and what stands of it.

python -I -X utf8 tools/pace_close.py v1a272 [more runs]

Every six minutes: the pace believed beside the true one of the next six (their army's growth and what they lost, from the harness's stats lines;
their lost buildings are in it, 5 to 22 % of it in v1a272), and the share of their standing army we knew of. Who grows and who makes units is
decided on both. v1a272: 0.96 of the true pace at 24:00, 0.27 at 48:00, while our grower grew on."""
import sys,re,collections,os
for run in sys.argv[1:]:
    A=collections.defaultdict(lambda:[0,0,0,0]); SD=collections.defaultdict(list)
    p=f'runs/{run}/g00/infolog_all.txt'; p=p if os.path.exists(p) else f'runs/{run}/g00/infolog.txt'
    half=(1+max((int(m[1]) for l in open(p,encoding='utf8',errors='replace') if 'stats f=' in l and (m:=re.search(r'team=(\d+)',l))),default=1))//2
    for l in open(p,encoding='utf8',errors='replace'):
        if 'stats f=' in l:
            d=dict(re.findall(r'(\w+)=([\d.]+)',l)); k=int(d['f'])//1800; h=int(d['team'])>=half
            A[k][h]+=float(d.get('army_m',0)); A[k][2+h]+=float(d.get('lost_m',0))
        elif '[ANV-SIDE]' in l:
            m=re.search(r'f=(\d+) \w+ margin=\S+ later=\S+ theirs=(\d+) pace=(\d+) inc=([\d.]+)v([\d.]+) .*secs=(\d+)',l)
            if m: SD[int(m[1])//1800].append((float(m[2]),float(m[3])/max(float(m[6]),1),float(m[4]),float(m[5])))
    o=[]
    for mn in range(6,60,6):
        if mn in A and mn+6 in A and SD.get(mn):
            a,b=A[mn],A[mn+6]; true=(b[1]-a[1]+b[3]-a[3])/360; mine=(b[0]-a[0]+b[2]-a[2])/360
            s=SD[mn]; av=lambda i:sum(x[i] for x in s)/len(s)
            o.append('%d: pace %.0f v true %.0f (%.2f), standing %.2f'%(mn,av(1),true,av(1)/max(true,1),av(0)/max(a[1],1)))
    print(run,' | '.join(o))

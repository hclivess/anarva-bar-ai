"""Practice 4v4s: aircraft plants among the first plants, plants by 8:00, and army and metal income of both sides. python -I -X utf8 first_plants.py <prefix> .. [seeds]"""
import re,os,sys
tot={}
for v in sys.argv[1:]:
    for s in range(1,13):
        f=f'runs/sim/{v}{s}/g00/infolog.txt'
        if not os.path.exists(f): continue
        a=[l for l in open(f,encoding='utf8',errors='replace') if '[HARNESS] stats' in l]
        if not any('f=25200 ' in l for l in a): continue
        S=lambda k,F,o: round(sum(float(re.search(k+r'=([\d.]+)',l)[1]) for l in a if f'f={F} ' in l and (int(re.search(r'team=(\d)',l)[1])<4)==o))
        pl=[re.search(r'\[ANV\] built \w*?(ap|lab|vp|sy|hp) t=(\d+)s',l) for t in range(4) for l in open(f.replace('.txt',f'_t{t}.txt' if t else '.txt'),encoding='utf8',errors='replace') if '[ANV] built' in l]
        pl=[m for m in pl if m]
        row=[sum(m[1]=='ap' and int(m[2])<150 for m in pl),sum(int(m[2])<=480 for m in pl)]+[S(k,F,o) for F in(9000,14400,18000,25200) for k in('army_m','m_inc') for o in(True,False)]
        tot.setdefault(v,[]).append(row)
        print(v,s,'air first',row[0],'plants 8:00',row[1],*(f'| {m} army {row[2+4*i]}:{row[3+4*i]} inc {row[4+4*i]}:{row[5+4*i]}' for i,m in enumerate(('5','8','10','14'))))
for v,r in tot.items(): print(v,len(r),'mean',[round(sum(x)/len(x),1) for x in zip(*r)])

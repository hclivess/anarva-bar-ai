"""Practice 4v4s: what parties of ours took and lost (3 and more), and metal killed and lost by the harness at the end. args: seeds versions.."""
import re,sys,os
for v in sys.argv[2:]:
    T=[0]*5
    for s in sys.argv[1].split(','):
        d=f'runs/sim/es_{v}_{s}/g00'; n=tk=ls=big=0; seen=set(); K={}; last=0
        for fn in('infolog.txt','infolog_t1.txt','infolog_t2.txt','infolog_t3.txt'):
            if not os.path.exists(f'{d}/{fn}'): continue
            for l in open(f'{d}/{fn}',encoding='utf8',errors='replace'):
                m=re.search(r'\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(\S+) .*?took=(-?[\d.]+) lost=(-?[\d.]+)',l)
                if m and int(m[2])>=3 and (m[1],m[2],m[3]) not in seen:
                    seen.add((m[1],m[2],m[3])); n+=1; tk+=float(m[4]); ls+=float(m[5].rstrip('.;')); big+=int(m[2])>=20
                m=re.search(r'\[HARNESS\] stats f=(\d+) .*?team=(\d) .*?killed_m=([\d.]+) lost_m=([\d.]+)',l)
                if m: last=int(m[1]); K.setdefault(last,{})[int(m[2])]=(float(m[3]),float(m[4]))
        k=K.get(last,{}); a=sum(x[0] for t,x in k.items() if t<4); b=sum(x[1] for t,x in k.items() if t<4)
        print(v,s,f'to {last/1800:.0f} min | parties {n} (20 and more: {big}) took {tk:.0f} lost {ls:.0f} | killed {a:.0f} lost {b:.0f}')
        T=[x+y for x,y in zip(T,(n,tk,ls,a,b))]
    print(' ',v,'ALL parties',T[0],f'took per lost {T[1]/max(1,T[2]):.2f} | killed per lost {T[3]/max(1,T[4]):.2f}')

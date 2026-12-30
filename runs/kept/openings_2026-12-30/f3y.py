import re
for tp,fa in((243,'Armada'),(245,'Legion'),(187,'Cortex')):
    for v in('back','x1','x3'):
        W=L=O=0;con=[];n5=[];f5=[];inc=[];ends=[]
        for s in range(1,7):
            t=open(f'runs/sim/f3_{tp}_{v}_{s}/g00/infolog.txt',errors='replace').read()
            r=re.search(r'RESULT winners=(\d)',t); W+=bool(r) and r[1]=='0'; L+=bool(r) and r[1]=='1'; O+=not r
            b=[(int(x),k) for k,x in re.findall(r'\[ANV\] built (\w+) t=(\d+)s',t)]
            c=[x for x,k in b if re.search(r'(ck|cv|ca|ch|muskrat|beaver|otter)$',k)]; con.append(c[0] if c else 999); n5.append(sum(x<=300 for x in c))
            m={(int(a)//1800,int(q)):(float(y),float(z)) for a,q,y,z in re.findall(r'HARNESS\] stats f=(\d+) .*?team=(\d) .*?army_m=(\S+) .*?m_inc=(\S+)',t)}
            if (5,0) in m: f5.append(m[5,0][0]); inc.append(m[5,0][1])
            k=re.search(r'\[ANV\] lost \w+com t=(\d+)s',t); ends.append(int(k[1]) if k else '-')
        print(f'{fa:6} {dict(seaold="03883e6",sea="installed",back="installed",x1="promise",x3="all three")[v]:9} won {W} lost {L} open {O} | first constructor {sorted(con)} by 5:00 {n5} | army at 5:00 {sum(f5)/max(1,len(f5)):.0f} metal/s {sum(inc)/max(1,len(inc)):.1f} | our Commander fell {ends}')

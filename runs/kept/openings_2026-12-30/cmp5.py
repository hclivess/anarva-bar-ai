import re,sys
for v in sys.argv[1:]:
    rows=[]
    for s in(1,2,3,4):
        A={}
        try: L=open(f'runs/sim/nh_{v}_{s}/g00/infolog.txt',errors='replace')
        except OSError: continue
        for l in L:
            m=re.search(r'HARNESS\] stats f=(\d+) dead=\w+ team=(\d) .*?army_m=(\S+) static_m=(\S+) m_inc=(\S+) e_inc=(\S+) .*?killed_m=(\S+) lost_m=(\S+)',l)
            if m: 
                k=(int(m[1])//1800,int(m[2])>3); a=A.setdefault(k,[0]*6)
                for i in range(6): a[i]+=float(m[i+3].split('/')[0])
        rows.append(A)
    for t in(3,4,5,7,10,14):
        r=[x for x in rows if (t,False) in x and (t,True) in x]
        if r:
            f=lambda i,b=False:sum(x[(t,b)][i] for x in r)/len(r)
            print(f'{v:5} {t:2}:00 n={len(r)} army {f(0):6.0f}/{f(0,True):6.0f} (each {" ".join("%.0f"%x[(t,False)][0] for x in r)}) metal {f(2):4.0f}/{f(2,True):4.0f} energy {f(3):5.0f}/{f(3,True):5.0f} killed {f(4):6.0f} lost {f(5):6.0f}')

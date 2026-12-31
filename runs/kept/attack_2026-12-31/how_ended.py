"""How parties of 3 and more at a seen goal ended (the `end` line's reason, numbers out), and what those took and lost. args: runs"""
import re,sys,collections
C=collections.defaultdict(lambda:[0,0.0,0.0,0,0.0])
for run in sys.argv[1:]:
    E={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        t=re.search(r'@t(\d)\s*$',l); t=t[1] if t else '0'
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) end (.*)',l)
        if m: E[t]=(int(m[1]),re.sub(r'[\d.]+','#',m[2].split('): ')[-1])[:60].replace('@t#','').strip()); continue
        m=re.search(r'\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?[\d.]+) loss=\S+ spot=known: took=(-?[\d.]+) lost=(-?[\d.]+)',l)
        if m and int(m[2])>=3:
            e=E.get(t); k=e[1] if e and abs(int(m[1])-e[0])<=30 else 'no end line'
            c=C[k]; c[0]+=1; c[1]+=float(m[4]); c[2]+=float(m[5]); c[3]+=float(m[4])<=0; c[4]+=float(m[3])
for k,c in sorted(C.items(),key=lambda x:-x[1][0])[:11]: print(c[0],'|',k,f'| told {c[4]:.0f} took {c[1]:.0f} lost {c[2]:.0f} | took nothing {c[3]}')

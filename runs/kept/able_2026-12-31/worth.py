import re,sys,collections
for t in(2,3):
    for v in('ot','ab','sh','he','po'):
        n=0; c=collections.Counter(); w=[]; sh=[]
        for l in open(f'{sys.argv[1]}/ab_{v}_{t}.txt',encoding='utf8',errors='replace'):
            m=re.search(r'\[ANV-FAC\] f=(\d+) (next|execute) (\w+) (\w+) v=(\S+)',l)
            if m and int(m[1])>14400: c['adv constructor' if m[3][3:] in('acv','ack','aca') else m[4]]+=1; n+=1
            for x in re.findall(r'(?:armacv|armack)=([\d.-]+)[^\[ ]*\[best=',l): w.append(float(x))
            for x in re.findall(r'purse=\S+?\+([\d.]+)x([\d.]+) ',l): sh.append(float(x[0])*float(x[1]))
        w.sort(); sh.sort(); print(f'T{t} {v}: choices {n}',dict(c.most_common(6)),'worth per cost: median',w[len(w)//2] if w else None,'purse median',round(sh[len(sh)//2],1) if sh else None)

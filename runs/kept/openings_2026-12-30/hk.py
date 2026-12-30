import re,sys
for v in('lead','life2','slow'):
    for s in(1,2,3,4):
        L=open(f'runs/sim/hk_{v}_{s}/g00/infolog.txt',errors='replace').read().split('\n'); b=[]; st={}; res=''
        for l in L:
            m=re.search(r'\[ANV\] built (\w+) t=(\d+)s',l)
            if m and int(m[2])<=300: b.append((int(m[2]),m[1]))
            m=re.search(r'HARNESS\] stats f=(\d+) .*?team=(\d) .*?army_m=(\S+) .*?m_inc=(\S+)',l)
            if m: st[(int(m[1])//1800,int(m[2]))]=(m[3],m[4])
            if 'HARNESS] RESULT' in l: res=l[-60:]
        con=[t for t,k in b if re.search(r'(ck|cv|ca|ch)$',k) and k.startswith('arm')]
        mob=[f'{t//60}:{t%60:02d}{k[3:]}' for t,k in b if k[3:] in('ck','cv','ca','fav','flash','art','janus','pw','sh','pincer','stump','mist','sam','beaver','flea','rock','ham')]
        print(v,s,'constructors to 5:00',len(con),'first',con[:1],' '.join(mob[:9]),'|',' '.join(f'{m}:{st.get((m,0))}v{st.get((m,1))}' for m in(5,8,11)).replace("'",''),res[:50])

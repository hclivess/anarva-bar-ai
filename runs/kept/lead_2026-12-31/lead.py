import re,collections,sys
r='runs/v1a256/g00/infolog.txt'; lo,hi=int(sys.argv[1])*1800,int(sys.argv[2])*1800
P=collections.Counter(); ends=collections.Counter(); sent=[]; mode=collections.Counter(); why=collections.Counter(); st=collections.Counter()
for l in open(r,encoding='utf8',errors='replace'):
    if '[ANV-' not in l: continue
    m=re.search(r'\[ANV-(RAIDP|ARMY|HOME)\].*?f=(\d+) (.*)',l)
    if not m or not lo<=int(m[2])<hi: continue
    t=(re.search(r'@t(\d)\s*$',l) or ['','0'])[1]
    if m[1]=='RAIDP':
        w=m[3].split()[0]; P[w]+=1
        if w=='end' or ' end ' in m[3][:20]: ends[re.sub(r'[\d(),.-]+','#',m[3])[:90]]+=1
        if w=='sent' or 'sent' in m[3][:30]: sent.append((int(m[2]),t,m[3][:230]))
        if w=='stay': why[m[3].split('s: ')[-1][:40].split(' @')[0]]+=1
    elif m[1]=='ARMY': mode[(t,m[3].split()[0])]+=1; q=re.search(r'walk=(\w+)',m[3]); st[q[1] if q else '-']+=1
print(P.most_common(14)); print(ends.most_common(8)); print(mode.most_common(12)); print(st.most_common(8)); print(why.most_common(6))
for s in sent[:14]: print(f'{s[0]//1800}:{s[0]%1800//30:02d} T{s[1]}',s[2])

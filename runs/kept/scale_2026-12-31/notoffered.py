"""For every Solar/Wind ordered (`[ANV-GO]`), what the pick just before said of the Advanced Solar and the Fusion: not in the decision, waits on energy, no site, below, or priced."""
import re,collections,sys
run=sys.argv[1]; lo,hi=float(sys.argv[2])*1800,float(sys.argv[3])*1800
for big in('advsol','fus'):
    C=collections.Counter(); ex=[]; st={}; lvl=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-(\w+)\] f=(\d+) u=(\d+)',l)
        if not m: continue
        tag,f,u=m[1],int(m[2]),m[3]; t=re.search(r'@t(\d)',l); u=(u,t[1] if t else '0'); s=st.setdefault(u,{})
        if s.get('f',-99)<f-60: s.clear()
        s['f']=f
        if tag in('DECIDE','PICK','EWAIT','BELOW'): s[tag]=s.get(tag,'')+l
        if tag=='GO':
            g=re.search(r'\] f=\d+ u=\d+ (arm|cor|leg)(solar|win)@',l)
            if g and lo<f<hi:
                k=g[1]+big; n=lambda a:re.search(rf'\b{k}(?![a-z])',s.get(a,''))
                if not any(a in s for a in('DECIDE','PICK','EWAIT','BELOW')): w='plan carried on, no new pick'
                elif re.search(rf'\b{k}@\d+s:',s.get('EWAIT','')): w='waits on energy'; x=re.search(rf'\b{k}@(\d+)s:(\d+)',s['EWAIT']); lvl['s'].append(int(x[1])); lvl['short'].append(int(x[2]))
                elif re.search(rf'{k}@\d',s.get('PICK','')): w='priced, not taken'
                elif n('BELOW'): w='below/no site: '+re.sub(r'[\d.,=-]+','',s['BELOW'][n('BELOW').end():][:14])
                elif not n('DECIDE') and 'DECIDE' in s: w='not in the decision'
                else: w='other'
                C[w]+=1
            s.clear()
    print(big,sum(C.values()),C.most_common(8),{k:sorted(v)[len(v)//2] for k,v in lvl.items() if v})

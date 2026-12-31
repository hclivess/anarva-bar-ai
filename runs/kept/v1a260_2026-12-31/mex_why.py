"""What our hunts' log said of whoever killed each extractor of ours, in the 40 s before it fell. args: run from to"""
import sys,re,collections
sys.path.insert(0,'tools'); import watch
run,a,b=sys.argv[1],float(sys.argv[2]),float(sys.argv[3])
D=watch.track(run)[1]
ds=[d for d in D if d[2] and a*1800<=d[0]<b*1800 and ('mex' in d[4] or 'moho' in d[4]) and d[7]>=100]
L=collections.defaultdict(list)
for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'\[ANV-HUNT\] f=(\d+) (.*)',l)
    if not m: continue
    for i in set(re.findall(r'#(\d+)',m[2])): L[i].append((int(m[1]),m[2]))
c=collections.Counter(); ex=collections.defaultdict(list)
for d in ds:
    q=[x for x in L.get(str(d[8]),[]) if d[0]-1200<=x[0]<=d[0]]
    if not q: k='never weighed' if str(d[8])!='-' else 'no killer named'
    else:
        sent=[x for x in q if re.match(r'\w+ #\d+ at ',x[1])]
        left=[x for x in q if x[1].startswith('left')]
        def why(x):
            for w in('no free','no win','not worth it'):
                if w in x[1]: return w
            return re.sub(r'.*?\) ','',x[1])[:25]
        r=collections.Counter(why(x) for x in left)
        k='hunters sent' if sent else 'refused: '+(' + '.join(sorted(r))) if r else 'other'
        ex[k].append((d[0]//1800,round((d[0]-(sent or left or q)[0][0])/30),(sent or left or q)[-1][1][:230]))
    c[k]+=1
print(c)
for k in ex: [print(k,x) for x in ex[k][::max(1,len(ex[k])//5)][:5]]
T=[]
for d in ds:
    s=[x for x in L.get(str(d[8]),[]) if d[0]-1200<=x[0]<=d[0] and re.match(r'\w+ #'+str(d[8])+r' at .* t=(\d+)',x[1])]
    if s: T.append((float(re.search(r' t=(\d+)',s[0][1])[1]),(d[0]-s[0][0])/30))
import statistics as st
if T: print('LATE',run,'hunts with a time',len(T),'walk told s (median)',st.median(t for t,_ in T),'extractor fell after s (median)',round(st.median(x for _,x in T)),'would have been in time',sum(t<=x for t,x in T))

"""Each new Solar chosen in a pick: was a wind generator priced beside it, and how far below. python -I why_solar.py <run>"""
import re,sys,collections,statistics as S
c=collections.Counter(); R=[]; ex=[]
for l in open(f'runs/{sys.argv[1]}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'\[ANV-PICK\] f=(\d+)',l)
    if not m: continue
    o=[]
    for x in re.finditer(r'(\w+):(\w+)@([\d,]+) v=(-?[\d.]+) t=([\d.]+)(\[[^|]*)',l): o.append((x[1],x[2][3:],float(x[4]),float(x[5]),x[6]))
    if not o: continue
    first=o[0]
    if first[1] not in('solar','win','advsol') or '[frame=' in first[4]: 
        c['first is other or a frame']+=1; continue
    c['first '+first[1]]+=1
    if first[1]!='solar': continue
    w=[x for x in o if x[1]=='win']
    if not w: c['solar, no wind priced']+=1; ex.append(l); continue
    f=lambda x,k:float(re.search(k+r'=(-?[\d.]+)',x[4])[1])
    R.append((first[2]/max(first[3],1),w[0][2]/max(w[0][3],1),first[2],w[0][2],first[3],w[0][3],f(first,'cost'),f(w[0],'cost'),f(first,'tt'),f(w[0],'tt'),f(first,'pE'),f(first,'short')))
print(c); 
for n,i in(('v/t',0),('v',2),('t',4),('cost',6),('tt',8)): print(n,'solar',round(S.median(x[i] for x in R),1),'wind',round(S.median(x[i+1] for x in R),1))
print('solar has higher v/t',sum(x[0]>x[1] for x in R),'higher v',sum(x[2]>x[3] for x in R),'of',len(R),'pE',S.median(x[10] for x in R),'short',S.median(x[11] for x in R))
print(collections.Counter(tuple(re.findall(r'nosite=(\S+)',l)) for l in ex).most_common(4))
for l in ex[len(ex)//2:len(ex)//2+1]: print(l[l.index('[ANV'):][:900])
# the same energy from one walk: enough wind generators for the Solar's 20, one walk
fl=0; big=0
for x in R:
    n=20/10.6; s=x[0]; w=n*x[3]/max(x[9]+n*max(x[5]-x[9],1),1); fl+=w>s; 
print('wind better for the same energy from one walk',fl,'of',len(R))

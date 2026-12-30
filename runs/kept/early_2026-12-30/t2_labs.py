# what each lab of ours was told from 8:00 on: [ANV-FAC] lines by lab kind and the kind chosen, with their v= and face=, and one player's minute by minute
import re,sys,collections,statistics as S
g=sys.argv[1]; K={}; R=collections.defaultdict(list); forms=collections.Counter()
for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
    i=l.find('[ANV-FAC]')
    if i<0: continue
    s=l[i:]; m=re.match(r'\[ANV-FAC\] f=(\d+) (\w+) (\w+)',s)
    if not m or not 14400<=int(m[1])<=27000: continue
    forms[m[2]]+=1
    lab=re.search(r'\blab=(\w+)#?(\d*)|\b(arm\w*(?:lab|vp|ap|sy|hp|nanotc))#(\d+)|fac=(\w+)',s)
    v=re.search(r'\bv=(-?[\d.]+)',s); fc=re.search(r'face=(-?[\d.]+)',s); t=re.search(r'@t(\d)\s*$',l)
    R[m[2]].append((int(m[1]),m[3],lab[0] if lab else '?',float(v[1]) if v else 0,float(fc[1]) if fc else 0,t[1] if t else '?',len(s)))
print(forms.most_common(8))
for k,v in list(R.items())[:4]:
    print('==',k,len(v)); print('  labs',collections.Counter(x[2] for x in v).most_common(8)); print('  kinds',collections.Counter(x[1] for x in v).most_common(10)); print('  sample',v[len(v)//2])

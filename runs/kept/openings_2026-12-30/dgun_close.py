# every D-gun order at a target: did our Commander kill it within 2 s, and was a walk order given within half a second?
import sys,re,os,collections
sys.path.insert(0,'tools'); import watch
tab=collections.defaultdict(lambda:[0,0,0]); n=0; ex=[]
for g in sys.argv[1:]:
    p=f'runs/{g}/g00/infolog.txt'
    try: units,deaths,*_=watch.track(g)
    except Exception as e: print(g,'no track',repr(e)[:60]); continue
    dead=[(f,str(i),str(k)) for f,i,ours,team,kind,x,z,b,k,kk in deaths if not ours]
    dg=collections.defaultdict(list); sf=collections.defaultdict(list)
    for l in open(p,errors='replace'):
        if 'ANV-DGUN] f=' in l:
            m=re.search(r'ANV-DGUN\] f=(\d+) at (\w+)#(\d+) .*?cost=(\S+)',l); t=re.search(r'@t(\d)',l)
            if m: dg[t[1] if t else '0'].append((int(m[1]),m[3],m[2]))
        elif 'ANV-SAFE] f=' in l and re.search(r'com #\d+ leave',l):
            m=re.search(r'f=(\d+) \w+com #\d+ leave',l); t=re.search(r'@t(\d)',l)
            if m: sf[t[1] if t else '0'].append(int(m[1]))
    n+=1
    for t,L in dg.items():
        last={}
        for f,i,k in L:
            if f-last.get(i,-999)<60: last[i]=f; continue   # one try at a target
            last[i]=f
            walk=any(0<=s-f<=15 for s in sf[t]); kill=any(j==i and 0<=a-f<=60 for a,j,_ in dead)
            r=tab['walk after' if walk else 'left alone']; r[0]+=1; r[1]+=kill
            if walk and not kill and len(ex)<4: ex.append((g,t,f,k,i))
print(n,'games; tries, target dead within 2 s'); 
for k,v in tab.items(): print(k,v[0],v[1],f'{100*v[1]/max(1,v[0]):.0f}%')
print(ex)

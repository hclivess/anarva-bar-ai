# extractor trips by the order given (ANV-GO), 1:00-15:00: how each ended: built, dead, ran from a foe, another job (reason of the plan), helped, still under way
import re,sys,collections,statistics as S
sys.path.insert(0,'tools'); import watch
CON=re.compile(r'^(arm|cor|leg)(ck|cv|ca|ch|cs|csa|ack|acv|aca|com|muskrat|beaver|otter|fark)'); T=collections.Counter(); R=collections.Counter(); part=[]
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); dead=collections.defaultdict(list)
    for d in D:
        if d[2]: dead[str(d[1])].append(d[0])
    done=[];ev=collections.defaultdict(list);pick={}
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        i=l.find('[ANV')
        if i<0: continue
        s=l[i:i+420]; m=re.match(r'\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@(-?\d+),(-?\d+) v=(\S+) t=([\d.]+)',s)
        if m: ev[m[2]].append((int(m[1]),'go',m[3],int(m[4]),int(m[5]),float(m[7]),float(m[6]))); continue
        m=re.match(r'\[ANV-SAFE\] f=(\d+) \w+ #(\d+) leave',s)
        if m: ev[m[2]].append((int(m[1]),'ran')); continue
        m=re.match(r'\[ANV-(ASSIST|RESCUE|HELP|REPAIR|WRECK|RAISE)\] f=(\d+) (?:u=(\d+)|\w+ #(\d+)) ?(.{0,60})',s)
        if m and ('over the lead' in m[5] or m[1]!='ASSIST') and ' none' not in m[5] and ' done' not in m[5]: ev[m[3] or m[4]].append((int(m[2]),'other:'+m[1].lower())); continue
        m=re.match(r'\[ANV-PLAN\] f=(\d+) u=(\d+) (.*)',s)
        if m: pick[m[2],int(m[1])]=re.sub(r'\(.*','',re.sub(r'\d+','#',m[3]))[:45]
    built=collections.defaultdict(list); fr=0
    for l in open(f'runs/{g}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)==1 and c[0].strip().isdigit(): fr=int(c[0]); continue
        if len(c)>6 and re.search(r'mex$|moho$|amex|uwmex',c[1]) and int(c[0])<4 and c[6]=='100': built[round(float(c[3])/48),round(float(c[4])/48)].append(fr)
    for u,v in ev.items():
        for i,a in enumerate(v):
            if a[1]!='go' or not re.search(r'mex$|moho$|mext|amex',a[2]) or not 1800<=a[0]<27000: continue
            nx=next((b for b in v[i+1:] if b[0]>a[0] and not(b[1]=='go' and abs(b[3]-a[3])+abs(b[4]-a[4])<100)),None); e=nx[0] if nx else 10**9
            if any(b[1]=='go' and abs(b[3]-a[3])+abs(b[4]-a[4])<100 and 0<=a[0]-b[0]<3600 for b in v[:i]): continue
            x,z=round(a[3]/48),round(a[4]/48); st=[f for (p,q),L in built.items() if abs(p-x)<=1 and abs(q-z)<=1 for f in L]
            de=[f for f in dead.get(u,[]) if a[0]<=f<=min(e+60,a[0]+5400)]
            k='built' if any(a[0]<f<=min(e,a[0]+7200)+200 for f in st) else 'dead' if de else 'no end' if not nx else 'ran' if nx[1]=='ran' else nx[1] if nx[1].startswith('other') else 'new job'
            T[k]+=1
            if k=='new job': R[next((pick[u,f] for f in range(e-2,e+3) if (u,f) in pick),'no reason')]+=1; part.append(((e-a[0])/30,a[5]))
n=sum(T.values()); print(n,'trips',[(k,c,f'{100*c/n:.0f}%') for k,c in T.most_common()]); print('new job because',R.most_common(9)); print('after s, of told',S.median(p[0] for p in part),S.median(p[1] for p in part))

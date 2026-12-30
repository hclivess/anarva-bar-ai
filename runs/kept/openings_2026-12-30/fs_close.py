import re,os,collections
R=collections.defaultdict(list)
for n in range(228,245):
    p=f'runs/v1a{n}/g00/infolog.txt'
    if not os.path.exists(p): continue
    A={}; L=[]
    for l in open(p,errors='replace'):
        m=re.search(r'HARNESS\] stats f=(\d+) dead=(\w+) team=(\d) .*?army_m=([\d.]+)',l)
        if m: A[(int(m[3]),int(m[1])//1800)]=float(m[4])
        elif '[ANV-FAC]' in l:
            m=re.search(r'ANV-FAC\] f=(\d+) ',l); k=re.search(r' fs=(\d+) fe=(\d+)',l); T=re.search(r'@t(\d)',l); mt=re.search(r' meet=(\d+)',l)
            if m and k and T: L.append((int(m[1])/30,int(T[1]),int(k[1]),int(k[2]),int(mt[1]) if mt else 0))
    if (4,1) not in A: continue
    for s,T,fs,fe,meet in L:
        t=(s+meet)/60; a=int(t); w=t-a
        g=lambda T: None if (T,a) not in A or (T,a+1) not in A else A[(T,a)]*(1-w)+A[(T,a+1)]*w
        mine=g(T); foe=[g(x) for x in(4,5,6,7)]; ours=[g(x) for x in(0,1,2,3)]
        if mine is None or None in foe: continue
        b=next((i for i,(lo,hi) in enumerate(((60,120),(120,180),(180,240),(240,300),(300,420),(420,600),(600,900))) if lo<=s<hi),None)
        if b is not None: R[b].append((fs,mine,fe,sum(foe)/4,sum(ours)/4))
N=['1-2','2-3','3-4','4-5','5-7','7-10','10-15']
for b in sorted(R):
    v=R[b]; a=lambda i:sum(x[i] for x in v)/len(v)
    print(N[b],'min n',len(v),'| our fighters at the meeting: believed %.0f, true own %.0f (%.1fx) | theirs: believed %.0f, true a player %.0f (%.1fx)'%(a(0),a(1),a(0)/max(1,a(1)),a(2),a(3),a(2)/max(1,a(3))))

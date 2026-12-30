import sys,re,bisect,sqlite3,collections; sys.path.insert(0,'tools'); import watch
W={n:(m+e/58,s) for n,m,e,s in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,cost_e,static from unitdefs')}
for r in('v1a249','v1a248','v1a247','v1a244'):
    D=collections.defaultdict(list)
    for d in watch.track(r)[1]:
        if d[2] and d[4] in W and W[d[4]][1]: D[int(d[3])].append((d[0],W[d[4]][0]*(1 if d[7] is None else min(d[7],1))))
    L=[]
    for l in open(f'runs/{r}/g00/infolog.txt',errors='replace'):
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) none: .*v=(-?[\d.]+) worth=(\d+)/(\d+) fell=(\d+) loss=(\d+) held=(\d+) t=(\d+) us=(\d+) them=(\d+)(.*)',l)
        if not m: continue
        c=re.search(r'cost=(\d+)',m[11]); t=re.search(r'@t(\d)',l); t=int(t[1]) if t else 0
        f,secs=int(m[1]),int(m[8]); fell=sum(x[1] for x in D[t] if f<x[0]<=f+secs*30)
        L.append((f,float(m[3]),float(m[5]),float(m[6]),float(m[7]),float(c[1]) if c else 0,fell,secs,float(m[9]),float(m[10])))
    if not L: continue
    n=len(L); M=[sum(x[i] for x in L)/n for i in range(10)]
    print(r,'looks',n,'| gain %.0f+%.0f loss %.0f held %.0f of it front %.0f | ALL buildings that fell in those %.0f s with everyone at home: %.0f'%(M[1],M[2],M[3],M[4],M[5],M[7],M[6]),'| won but for held:',sum(x[1]+x[2]>x[3] for x in L),'| held above everything that fell:',sum(x[4]>x[6] for x in L))

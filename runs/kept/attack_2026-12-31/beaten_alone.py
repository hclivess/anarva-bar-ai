"""Parties of N+ ended 'beaten where it stands': the plain metal of the foes it expected ahead (here=[kind:count], Commanders at 1,250 left out), its own alive, and all our fighters within R of its middle. How often the party alone outweighs them, and how often all ours there do. args: N R runs"""
import sys,re,math,sqlite3,statistics as st; sys.path.insert(0,'tools')
import watch
N,R=int(sys.argv[1]),float(sys.argv[2]); db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud=dict(db.execute('select name,cost_m from unitdefs')); arm={r[0] for r in db.execute('select name from unitdefs where armed=1')}
A=[]
for run in sys.argv[3:]:
    U,D,last,h=watch.track(run); a=[]; sentn={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV-RAIDP]' not in l: continue
        p=l.strip()[-2:]; m=re.search(r'sent n=(\d+) of \d+ to \((\d+),(\d+)\)',l)
        if m: sentn[p]=int(m[1]); continue
        m=re.search(r'f=0*(\d+) end n=(\d+) at \((\d+),(\d+)\) spot \((\d+),(\d+)\): beaten where it stands here=\[([^\]]*)\]',l)
        if not m or sentn.get(p,0)<N: continue
        f=int(m[1]); c=(int(m[3]),int(m[4])); foes=sum(ud.get(k,0)*float(n) for k,n in re.findall(r'(\w+):([\d.]+)',m[7]) if not k.endswith('com'))
        near=[]
        for u,v in U.items():
            if v[0] and v[2] in arm and not v[2].endswith('com') and v[3]:
                q=min(v[3],key=lambda x:abs(x[0]-f))
                if abs(q[0]-f)<200: near.append((math.dist(q[1:3],c),ud[v[2]]))
        near.sort(); mine=sum(x[1] for x in near[:int(m[2])]); a.append((f/1800,mine,foes,sum(x[1] for x in near if x[0]<R)))
    A+=a
    if a: print(run,len(a),'parties; median party %.0f, foes ahead %.0f, all ours within %d %.0f | party outweighs %d, all ours outweigh %d, by 1.5x %d'%(st.median(x[1] for x in a),st.median(x[2] for x in a),R,st.median(x[3] for x in a),sum(x[1]>x[2] for x in a),sum(x[3]>x[2] for x in a),sum(x[3]>1.5*x[2] for x in a)))
print('all',len(A),'party outweighs',sum(x[1]>x[2] for x in A),'all ours',sum(x[3]>x[2] for x in A),'by 1.5x',sum(x[3]>1.5*x[2] for x in A))

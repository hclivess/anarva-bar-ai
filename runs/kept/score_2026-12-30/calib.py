# which number, at which minute, told how our real games v BARb ended (v1a*: 1v1 and 4v4): AUC of won against lost, and Spearman with the outcome (won sooner > won later > lost later > lost sooner)
import re,glob,collections,json,math
G=[]
for p in glob.glob('runs/v1a*/g00/infolog.txt'):
    g=p.replace('\\','/').split('/')[1]
    if g=='v1a169': continue
    d=collections.defaultdict(list); n=set(); res=None; last=0
    for l in open(p,errors='replace'):
        if '[HARNESS]' not in l: continue
        m=re.search(r'stats f=(\d+) dead=\w+ team=(\d+) .*?army_m=(\S+) static_m=(\S+) m_inc=(\S+) e_inc=(\S+) .*?killed_m=(\S+) lost_m=(\S+)',l)
        if m: n.add(int(m[2])); d[int(m[1])//1800].append((int(m[2]),*map(float,m.groups()[2:]))) ; continue
        m=re.search(r'f=0*(\d+)\].*RESULT winners=(\d)',l)
        if m: res=(int(m[2]),int(m[1])/1800)
    if not res or not n or len(n) not in(2,8): continue
    h=len(n)//2; M={}
    for k,v in d.items():
        r=[x for x in v if isinstance(x,tuple)]; M[k]=[[sum(x[1+i] for x in r if (x[0]<h)==(s==0)) for i in range(6)] for s in(0,1)]
    G.append(dict(g=g,won=res[0]==0,end=res[1],n=len(n),M=M))
json.dump(G,open('runs/kept/score_2026-12-30/games.json','w'))
print('games',len(G),'won',sum(x['won'] for x in G),'4v4',sum(x['n']==8 for x in G))
sh=lambda a,b:a/(a+b) if a+b>0 else .5
F={'army':lambda o,t:sh(o[0],t[0]),'static':lambda o,t:sh(o[1],t[1]),'metal/s':lambda o,t:sh(o[2],t[2]),'energy/s':lambda o,t:sh(o[3],t[3]),'kill share':lambda o,t:sh(o[4],t[4]),
 'army+static':lambda o,t:sh(o[0]+o[1],t[0]+t[1]),'geo3':lambda o,t:(sh(o[0],t[0])*sh(o[1],t[1])*sh(o[2],t[2]))**(1/3),'mean3':lambda o,t:(sh(o[0],t[0])+sh(o[1],t[1])+sh(o[2],t[2]))/3,'mean army,metal':lambda o,t:(sh(o[0],t[0])+sh(o[2],t[2]))/2}
def rk(v):
    s=sorted(range(len(v)),key=lambda i:v[i]); r=[0]*len(v); i=0
    while i<len(s):
        j=i
        while j+1<len(s) and v[s[j+1]]==v[s[i]]: j+=1
        for k in range(i,j+1): r[s[k]]=(i+j)/2
        i=j+1
    return r
def sp(a,b):
    a,b=rk(a),rk(b); ma,mb=sum(a)/len(a),sum(b)/len(b); c=sum((x-ma)*(y-mb) for x,y in zip(a,b)); q=math.sqrt(sum((x-ma)**2 for x in a)*sum((y-mb)**2 for y in b)); return c/q if q else 0
def auc(v,w):
    P=[x for x,y in zip(v,w) if y]; N=[x for x,y in zip(v,w) if not y]; return sum((p>n)+.5*(p==n) for p in P for n in N)/(len(P)*len(N)) if P and N else float('nan')
out=lambda x:1/x['end'] if x['won'] else -1/x['end']
for nm,sel in(('1v1',lambda x:x['n']==2),('4v4',lambda x:x['n']==8)):
    print(nm,'rows: number | minute: AUC/Spearman')
    mins=(3,5,8,10,12,15)
    for k,f in F.items():
        row=[]
        for mi in mins:
            q=[x for x in G if sel(x) and mi in x['M'] and x['end']>mi+1]
            v=[f(*x['M'][mi]) for x in q]; row.append(f"{auc(v,[x['won'] for x in q]):.2f}/{sp(v,[out(x) for x in q]):+.2f}(n{len(q)})" if len(q)>4 else '-')
        print(f'{k:16}',' '.join(row))

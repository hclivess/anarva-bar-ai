"""Parties of 3 and more at a seen goal: true metal of their fighters and towers within 1200 of the goal when it was sent, halfway, and when it ended; the strength told
(them/us of the `sent` line); how far the party's middle still was at its end. By what it took. args: runs"""
import re,sys,sqlite3,bisect,statistics as st
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
ud={n:(m,ar,bu) for n,m,ar,bu in db.execute('select name,cost_m,armed,builder from unitdefs')}
A=[]
for run in sys.argv[1:]:
    U=watch.track(run)[0]; T=[]; f=None; S={}
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4: f=int(re.search(r'\d+',l)[0]); S[f]=[]
        elif int(c[0])>3 and ud.get(c[1],(0,0,0))[1] and float(c[6])>=100: S[f].append((c[1],float(c[3]),float(c[4])))
    keys=sorted(S); mobile={u[2] for u in U.values()}
    E=[(ud[u[2]][0],u[3],[p[0] for p in u[3]]) for u in U.values() if not u[0] and u[3] and ud.get(u[2],(0,0,0))[1] and not u[2].endswith('com')]
    O=[(ud[u[2]][0],u[3][0][0],u[3][-1][0]) for u in U.values() if u[0] and u[3] and ud.get(u[2],(0,0,0))[1] and not u[2].endswith('com') and not ud[u[2]][2]]
    def mean(f):  # the mean metal of a fighter of ours then: the log has a party's count, not its metal
        q=[c for c,a,b in O if a<=f<=b]; return sum(q)/max(1,len(q))
    def there(f,x,z,r=1200):
        m=0
        for c,P,t in E:
            j=bisect.bisect_right(t,f)-1
            if j>=0 and t[-1]>=f and (P[j][1]-x)**2+(P[j][2]-z)**2<=r*r: m+=c
        b=S[keys[max(0,bisect.bisect_right(keys,f)-1)]]
        return m,sum(ud[k][0] for k,X,Z in b if k not in mobile and (X-x)**2+(Z-z)**2<=r*r)
    P=[];end={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        t=re.search(r'@t(\d)\s*$',l); t=t[1] if t else '0'
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to \(([\d.]+),([\d.]+)\) v=\S+ (\w+) .*?worth=\S+?/([\d.]+).*? us=(\d+) them=(\d+)',l)
        if m: P.append((t,int(m[2]),float(m[6]),int(m[1]),float(m[3]),float(m[4]),int(m[7]),int(m[8]))); continue
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) end (.*)',l)
        if m: end[t]=(int(m[1]),m[2]); continue
        m=re.search(r'\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?[\d.]+) loss=\S+ spot=known: took=(-?[\d.]+) lost=(-?[\d.]+)',l)
        if not m or int(m[2])<3: continue
        q=[s for s in P if s[0]==t and s[1]==int(m[2]) and abs(s[2]-float(m[3]))<=1.5]
        if not q: continue
        s=q[-1]; P.remove(s); f1=int(m[1]); why=end.get(t,(0,''))[1]
        why='beaten' if 'beaten' in why else 'target gone' if 'target is gone' in why else 'base call' if 'base of ours' in why else 'other'
        a=there(s[3],s[4],s[5]); b=there(f1,s[4],s[5]); A.append((float(m[4])>0,why,sum(a),sum(b),a[1],b[1],s[6]/max(1,s[7]),(f1-s[3])/30,run,s[6]/max(1,s[1]*mean(s[3])),s[7]/max(1,sum(a)),s[1]*mean(s[3])))
def row(name,q):
    if q: print(f'{name}: {len(q)} | there at the start {st.median(r[2] for r in q):.0f} (towers {st.median(r[4] for r in q):.0f}), at the end {st.median(r[3] for r in q):.0f} (towers {st.median(r[5] for r in q):.0f}); sums {sum(r[2] for r in q)/len(q):.0f} -> {sum(r[3] for r in q)/len(q):.0f} | told ours/theirs {st.median(r[6] for r in q):.2f} | out {st.median(r[7] for r in q):.0f} s')
row('took something',[r for r in A if r[0]]); row('took nothing',[r for r in A if not r[0]])
for w in('beaten','target gone','base call','other'): row(w,[r for r in A if r[1]==w])

# strength told per true metal: ours (party) and theirs (within 1200 of the goal): theirs far under ours = much there was not counted
for n,q in(('beaten',[r for r in A if r[1]=='beaten']),('took',[r for r in A if r[0]]),('nothing',[r for r in A if not r[0]])):
    print(n,'party metal',round(st.median(r[11] for r in q)),'| strength told per metal: ours',round(st.median(r[9] for r in q),2),'theirs',round(st.median(r[10] for r in q),2),'| more true metal there at the start than in the party:',sum(r[2]>r[11] for r in q),'at the end:',sum(r[3]>r[11] for r in q),'of',len(q))

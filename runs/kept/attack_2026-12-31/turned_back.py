"""Parties of N+ called off as 'beaten where it stands': when, how far from the goal, their fighters' true metal at sending and at the turn, the foes' true metal within 900 of the party's middle at the turn, all our fighters within 900 there, and what the party lost and killed within 900 up to the turn and in the 30 s after. args: min size, runs"""
import sys,re,math,sqlite3; sys.path.insert(0,'tools')
import watch
N=int(sys.argv[1]); ud=dict(sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m from unitdefs')); arm={r[0] for r in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name from unitdefs where armed=1')}
tot=[]
for run in sys.argv[2:]:
    U,D,last,h=watch.track(run); T=[l for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace') if '[ANV-RAIDP]' in l]
    dead={int(d[1]):d for d in D}; sent={}
    def at(P,f):
        p=min(P,key=lambda x:abs(x[0]-f)) if P else None
        return p if p and abs(p[0]-f)<200 else None
    for l in T:
        p=l.strip()[-2:]; m=re.search(r'f=0*(\d+) sent n=(\d+) of \d+ to \((\d+),(\d+)\) v=\S+ (\w+).* us=(\d+) them=(\d+).*units=\[([^\]]*)\]',l)
        if m: sent[p,m[3],m[4]]=(int(m[1]),int(m[2]),m[5],int(m[6]),int(m[7]),[int(x) for x in re.findall(r'\d+',m[8])]); continue
        m=re.search(r'f=0*(\d+) end n=(\d+) at \((\d+),(\d+)\) spot \((\d+),(\d+)\): beaten where it stands.*?odds=([\d.]+) party=(\d+)',l)
        if not m or (p,m[5],m[6]) not in sent: continue
        s=sent[p,m[5],m[6]]
        if s[1]<N: continue
        f=int(m[1]); c=(int(m[3]),int(m[4])); near=lambda side:sum(ud.get(v[2],0) for u,v in U.items() if bool(v[0])==side and v[2] in arm and not v[2].endswith('com') and (q:=at(v[3],f)) and math.dist(q[1:3],c)<900)
        mt=lambda us:sum(ud.get(U[u][2],0) for u in us if u in U)
        alive=[u for u in s[5] if u not in dead or dead[u][0]>f]
        k=lambda a,b,side:sum(ud.get(d[4],0) for d in D if bool(d[2])==side and a<=d[0]<b and math.dist((float(d[5]),float(d[6])),c)<900 and d[4] in arm)
        r=(mt(s[5]),mt(alive),near(True),near(False)); tot.append(r)
        print(run,f'{f/1800:.1f} {p} {s[2]} sent {s[1]} ({r[0]:.0f}) left {len(alive)} ({r[1]:.0f}) {math.dist(c,(int(m[5]),int(m[6]))):.0f} short | within 900: ours {r[2]:.0f} theirs {r[3]:.0f} | fell there before: ours {k(s[0],f,True):.0f} theirs {k(s[0],f,False):.0f}; 30 s after: {k(f,f+900,True):.0f} / {k(f,f+900,False):.0f} | odds={m[7]} party={m[8]}')
n=len(tot); print(n,'parties; ours within 900 outweighed theirs in',sum(a[2]>a[3] for a in tot),'twice in',sum(a[2]>2*a[3] for a in tot),'; metal still alive',f'{sum(a[1] for a in tot)/max(sum(a[0] for a in tot),1):.2f}')

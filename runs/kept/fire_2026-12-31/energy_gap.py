"""Energy and metal income a team of four, ours and BARb's (harness stats) beside the 4v4 winners' (stats table), by minute; energy per metal of income. args: runs"""
import sys,re,sqlite3,collections,statistics as st
M=(5,8,10,12,15,20,25); R=collections.defaultdict(list)
for run in sys.argv[1:]:
    Q=collections.defaultdict(lambda:[0,0,0])
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'HARNESS\] stats f=(\d+) .*?team=(\d+) .*? m_inc=([\d.]+) e_inc=([\d.]+)',l)
        if m and int(m[1])%1800==0 and int(m[1])//1800 in M: x=Q[int(m[2])//4,int(m[1])//1800]; x[0]+=float(m[3]); x[1]+=float(m[4]); x[2]+=1
    for k,x in Q.items(): R[k].append(x[:2])
b=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
for g, in b.execute("select id from replays where format='4v4'").fetchall():
    won=[t for t,w in b.execute('select team,won from teams where replay_id=?',(g,)) if w]
    for m in M:
        r=b.execute(f"select sum(m_inc),sum(e_inc),count(*) from stats where replay_id=? and minute=? and team in ({','.join(map(str,won)) or 'null'})",(g,m)).fetchone()
        if r[2]>=3: R['w',m].append(r[:2])
for k,n in((0,'ours'),(1,'BARb'),('w','winners')): print(f'{n:8}',' | '.join(f"{m}: m {st.median(x[0] for x in R[k,m]):.0f} e {st.median(x[1] for x in R[k,m]):.0f} ({st.median(x[1]/max(x[0],1) for x in R[k,m]):.0f} a metal)" for m in M if R[k,m]))

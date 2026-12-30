# each minute, ours/theirs summed over the side: army, static, metal/s, energy/s, killed, lost. args: runs
import re,sys,collections
for g in sys.argv[1:]:
    t=open(f'runs/{g}/g00/infolog.txt',errors='replace').read(); d=collections.defaultdict(lambda:[[0]*6,[0]*6]); n=set()
    for f,tm,a,st,mi,ei,k,l in re.findall(r'stats f=(\d+) dead=\w+ team=(\d) .*?army_m=(\S+) static_m=(\S+) m_inc=(\S+) e_inc=(\S+) .*?killed_m=(\S+) lost_m=(\S+)',t): n.add(int(tm)); d[int(f)//1800].setdefault if 0 else d[int(f)//1800][0 if int(tm)<4 else 1].__iadd__([[int(tm)]+[float(x) for x in(a,st,mi,ei,k,l)]])
    h=1 if len(n)<=2 else 4; print('==',g,'army | static | metal | energy | lost')
    for m in sorted(d):
        r=[x for x in d[m][0][6:]+d[m][1][6:]]; s=[[sum(x[1+i] for x in r if (x[0]<h)==(k==0)) for i in range(6)] for k in(0,1)]
        if m in(1,2,3,4,5,6,8,10,12,14,17,20): print(f'{m:3} {s[0][0]:6.0f}/{s[1][0]:6.0f} | {s[0][1]:6.0f}/{s[1][1]:6.0f} | {s[0][2]:4.0f}/{s[1][2]:4.0f} | {s[0][3]:5.0f}/{s[1][3]:5.0f} | {s[0][5]:6.0f}/{s[1][5]:6.0f}')

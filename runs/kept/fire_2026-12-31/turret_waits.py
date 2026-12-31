"""Looks (4-12 min) at which a Construction Turret was left out for energy ([ANV-BELOW] nanotc:ewait[t:short]) against that player's true stores within 30 s ([HARNESS] stats), and what the builder set out for in the next 10 s. args: runs"""
import re,collections,sys
for run in sys.argv[1:]:
    S=collections.defaultdict(list); W=[]; did=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[HARNESS\] stats f=(\d+) .*?team=([0-3]) .*? e_inc=([\d.]+) m=(\d+)/(\d+) e=(\d+)/(\d+).*? bp=([\d.]+) bp_used=([\d.]+)',l)
        if m: g=m.groups(); S[g[1]].append(dict(zip(('f','inc','m','ms','e','es','bp','used'),[int(g[0])]+[float(x) for x in g[2:]])))
        m=re.search(r'\[ANV-BELOW\] f=0*(\d+) u=(\d+) .*nanotc:ewait\[(\d+)s:(\d+)\].*@t(\d)',l)
        if m: W.append((int(m[1]),m[2],int(m[3]),int(m[4]),m[5]))
        m=re.search(r'\[ANV-GO\] f=0*(\d+) u=(\d+) (\w+)@',l)
        if m: did[m[2]].append((int(m[1]),m[3][3:]))
    R=[]; nxt=collections.Counter(); who=collections.Counter()
    for f,u,t,s,p in W:
        a=[x for x in S[p] if abs(x['f']-f)<=900]
        if 7200<=f<21600 and a:
            x=a[0]; R.append((x['e']/max(x['es'],1),x['m']/max(x['ms'],1),x['used']/max(x['bp'],1),t,s,x['inc'])); who[p]+=1
            n=[k for g,k in did[u] if f<=g<f+300]; nxt[n[0] if n else 'nothing']+=1
    med=lambda i:sorted(r[i] for r in R)[len(R)//2] if R else 0
    print(run,len(R),'looks',dict(who),'| energy store %.0f%% full (over half full: %d), metal store %.0f%%, build power used %.0f%%, energy income %.0f; short by %d energy at %d s |'%(100*med(0),sum(r[0]>.5 for r in R),100*med(1),100*med(2),med(5),med(4),med(3)),nxt.most_common(6))

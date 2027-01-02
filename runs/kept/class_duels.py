# Ground fighters v ground fighters over the real games by cost class: what each class pair killed of each other. First whole, then 4v4s since v1a254 alone
import json,sqlite3
C={n:(m,s,a,f) for n,m,s,a,f in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air from unitdefs')}
fit=lambda x:x in C and C[x][1] and C[x][2] and not C[x][3] and 'com' not in x
c=lambda x:0 if C[x][0]<200 else 1 if C[x][0]<500 else 2 if C[x][0]<1500 else 3
N=('<200','200-500','500-1500','>1500'); J=json.load(open('runs/academy_duels.json'))
for name,runs in (('all',list(J)),('since v1a260',[r for r in J if int(r[3:])>=260])):
    K=[[[0]*4 for _ in N] for _ in (0,1)]
    for r in runs:
        for i,w in enumerate(('ours','theirs')):
            for k,v in J[r][w].items():
                if fit(k):
                    for x,n in v.items():
                        if fit(x): K[i][c(k)][c(x)]+=C[x][0]*n
    G=[sum(map(sum,k)) for k in K]; print(f'\n{name}: {len(runs)} games, we killed {G[0]:,} they {G[1]:,} = x{G[1]/G[0]:.2f}; rows our class, columns theirs: killed by us / by them (thousands)')
    for a in range(4): print(f'{N[a]:9}',' | '.join(f'{N[b]:>8} {K[0][a][b]/1e3:6.0f}/{K[1][b][a]/1e3:<6.0f}' for b in range(4)),f'| lost {sum(K[1][b][a] for b in range(4))/G[1]:.0%} of ours')
    print('lost by class, theirs:',', '.join(f'{N[b]} {sum(K[0][a][b] for a in range(4))/G[0]:.0%}' for b in range(4)))
f=lambda s,o:(sum(C[x][0]*n for g in J.values() for x,n in g[s].get('armfboy',{}).items() if fit(x)),1400*sum(v.get('armfboy',0) for g in J.values() for k,v in g[o].items() if fit(k)))
for s,o in (('ours','theirs'),('theirs','ours')): a,b=f(s,o); print('Fatboy',s,f'fighters only: killed {a:,} lost {b:,} = {a/b:.2f}')

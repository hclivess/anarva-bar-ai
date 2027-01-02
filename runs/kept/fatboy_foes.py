# What a kind kills and what kills it, by class of metal cost: fighters only, metal. Usage: fatboy_foes.py <kind> <run>...
import sys,collections,sqlite3
sys.path.insert(0,'tools'); import live,watch
C={n:(m,s,a) for n,m,s,a in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed from unitdefs')}
k=sys.argv[1]; K=collections.Counter(); L=collections.Counter(); kn=collections.Counter(); ln=collections.Counter()
c=lambda u:'under 200' if C[u][0]<200 else '200-500' if C[u][0]<500 else '500-1500' if C[u][0]<1500 else 'over 1500'
for run in sys.argv[2:]:
    for d in watch.track(run)[1]:
        if d[4] not in C or d[9] not in C: continue
        if not d[2] and d[9]==k and C[d[4]][1]: K[c(d[4])]+=C[d[4]][0]; kn[c(d[4])]+=1
        if d[2] and d[4]==k: L[c(d[9])]+=C[k][0]; ln[c(d[9])]+=1
for x in ('under 200','200-500','500-1500','over 1500'): print(f'{x:10} killed {kn[x]:4} = {K[x]:7,.0f} metal | {k} lost to them {ln[x]:3} = {L[x]:7,.0f}')

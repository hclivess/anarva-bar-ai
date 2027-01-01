"""What one more metal a second costs, each way, from the unit facts: metal put in (energy and work turned into metal by what they cost to make themselves), and the seconds until it is paid back.
Energy: the cheapest producer's metal over the seconds it runs (H). Work: a Construction Turret's or Butler's price over the work it does in H. python -I grow_math.py <wind energy/s> <H s>"""
import sys,sqlite3
q=sqlite3.connect('file:C:/Users/cyphernormie/bar/runs/replays_deep.db?mode=ro',uri=True); U={r[0]:r[1:] for r in q.execute('select name,cost_m,cost_e,buildtime,buildpower from unitdefs')}
W,H=float(sys.argv[1]),float(sys.argv[2]); G={'armwin':W,'armsolar':20,'armadvsol':80,'armfus':750,'armafus':3000}
pe=pw=0.0
full=lambda k:U[k][0]+U[k][1]*pe+U[k][2]*pw
for _ in range(60):   # prices of energy and work from each other until they stand still
    pe=min(full(k)/(e*H) for k,e in G.items()); pw=min(full(k)/(U[k][3]*H) for k in('armnanotc','armfark','armck'))
print(f'wind {W}, {H:.0f} s to run: 1,000 energy costs {1000*pe:.1f} metal, 1,000 work {1000*pw:.1f} metal')
print('one energy/s costs, all in:',', '.join(f'{k[3:]} {full(k)/e:.1f} (metal alone {U[k][0]/e:.1f})' for k,e in G.items()))
for k,e,m in(('armmakr',70,1.0),('armmmkr',600,10.3)):
    for g in('armwin','armadvsol','armfus'):
        c=(full(k)+e*full(g)/G[g])/m; print(f'  one metal/s by {k[3:]} on {g[3:]}: {c:.0f} metal, paid back in {c:.0f} s')
for n,gain in(('first extractor spot 2/s',None),):
    pass
print(f'  one metal/s by an extractor upgrade (+6.0/s, `gm` of the picks): {full("armmoho")/6:.0f}; by a new extractor (+2.0/s): {full("armmex")/2:.0f}')
print('100 build power, all in:',', '.join(f'{k[3:]} {100*full(k)/U[k][3]:.0f}' for k in('armnanotc','armfark','armck','armack','armaca','armrectr')))

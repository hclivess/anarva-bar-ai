"""Of the fighters a goal could take at each look that sent nobody (`[ANV-RAIDP] none:`, own + allies' pool), the share left out as beaten where they stand, with a foe on them, and free. args: runs"""
import re,sys
for run in sys.argv[1:]:
    R={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV-RAIDP]' not in l or ' none: free=' not in l: continue
        g=lambda p:(lambda m:[int(x) for x in m.groups()] if m else None)(re.search(p,l))
        f,free,pool,out=g(r'\] f=0*(\d+) none'),g(r'none: free=(\d+)'),g(r'pool=(\d+)\+(\d+)'),g(r'foe=(\d+) beaten=(\d+)')
        if not(f and free and pool and out): continue
        s=R.setdefault(min(f[0]//18000,5),[0]*5)
        for i,x in enumerate((sum(pool),out[1],out[0],free[0],1)): s[i]+=x
    print(run,' | '.join(f'{b*10}+ min: {s[0]/s[4]:.0f} there, beaten {100*s[1]/max(s[0],1):.0f}%, foe {100*s[2]/max(s[0],1):.0f}%, free {100*s[3]/max(s[0],1):.0f}%' for b,s in sorted(R.items())))

"""Looks of a builder ([ANV-BELOW]) where every other factory was left out for the kind the plan holds (plankind[K]) while K itself was below nothing at that look or had no place: per game and player, the first and last time and how many. args: runs"""
import re,sys,collections
for run in sys.argv[1:]:
    low={}; R=collections.defaultdict(list); first={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV\] built (\w+) t=(\d+)s.*@t(\d)',l)
        if m and re.fullmatch(r'(arm|cor|leg)(lab|vp|ap|hp|sy|fhp)',m[1]): first.setdefault(m[3],int(m[2]))
        m=re.search(r'\[ANV-BELOW\] f=0*(\d+) u=(\d+) .*@t(\d)',l)
        if not m: continue
        k=(m[3],m[2],int(m[1])//5)
        for x in re.finditer(r'(?:below nothing: |\| )([a-z]+)@[0-9,]+ v=(-?\d+)',l): low.setdefault(k,set()).add(x[1])
        p=re.search(r'plankind\[(\w+)\]',l)
        if p:
            b=p[1] in low.get(k,()); n=re.search(r'\b'+p[1]+r':([a-z][^,\[]*)',l)
            R[m[3],p[1]].append((int(m[1])/1800,b or bool(n)))
    print(run,'first plant s',dict(sorted(first.items())),'|',[(t,k[3:],f'{sum(x[1] for x in v)}/{len(v)}',f'{min(y):.1f}-{max(y):.1f} min' if (y:=[x[0] for x in v if x[1]]) else '-') for (t,k),v in sorted(R.items())])

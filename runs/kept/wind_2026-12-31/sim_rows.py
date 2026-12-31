"""Wind in a row and generators finished by 10 min, a player, in practice games. python -I sim_rows.py <glob with {v}> <players> <versions>"""
import re,sys,glob,collections,statistics as S
for v in sys.argv[3:]:
    rows=[]; b=collections.Counter(); n=0
    for p in glob.glob(sys.argv[1].replace('{v}',v)+'/g00/infolog*.txt'):
        J=collections.defaultdict(list); n+=1
        for l in open(p,encoding='utf8',errors='replace'):
            m=re.search(r'\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@',l)
            if m and int(m[1])<18000: J[m[2]].append('w' if m[3][3:]=='win' else 'o')
            m=re.search(r'\[ANV\] built \w{3}(\w+) t=(\d+)',l)
            if m and int(m[2])<=600: b[m[1]]+=1
        rows+=[len(x) for q in J.values() for x in re.findall('w+',''.join(q))]
    print(v,'players',n,'wind in a row',round(S.mean(rows or [0]),2),'in rows of 3 or more',f'{sum(x for x in rows if x>2)/max(sum(rows),1):.0%}','| by 10 min a player:',{k:round(b[k]/n,1) for k in('win','solar','advsol','tide','mex','makr','nanotc','lab','vp','ck','cv')})

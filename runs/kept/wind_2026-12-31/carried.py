"""Generators from choice to building: ordered, finished, lost, by 5 min; and how long the options were chosen but not ordered. python -I carried.py <run>"""
import re,sys,collections
c=collections.defaultdict(collections.Counter); who=collections.defaultdict(set)
for l in open(f'runs/{sys.argv[1]}/g00/infolog.txt',encoding='utf8',errors='replace'):
    t=re.search(r'@t(\d)',l[-12:]); t=t[1] if t else '0'
    m=re.search(r'\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@([\d,]+)',l)
    if m and m[3][3:] in('solar','win','advsol','tide'): c[int(m[1])//9000]['go '+m[3][3:]]+=1; who[int(m[1])//9000,m[3][3:]].add(m[4])
    m=re.search(r'\[ANV\] built (\w+) t=(\d+)',l)
    if m and m[1][3:] in('solar','win','advsol','tide'): c[int(m[2])//300]['built '+m[1][3:]]+=1
    m=re.search(r'\[ANV-PICK\] f=(\d+).*?\| energy:(\w+)@([\d,]+) v=([\d.-]+)',l)
    if m and float(m[4])>0 and l.count('energy:'):
        i=l.index('energy:'); 
        if l[l.index(' | ')+3:].startswith('energy:'): c[int(m[1])//9000]['picked '+m[2][3:]]+=1
for k in sorted(c):
    if k<6: print(k*5,'min',{x:c[k][x] for x in sorted(c[k])},'| places',{b:len(v) for (a,b),v in who.items() if a==k})

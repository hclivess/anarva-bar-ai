"""The opening plan's forecast of our extractors (xt= of the chosen first job, [ANV-ORDER] sim at f=2) against when they stood. python -I xt_close.py <runs>"""
import re,sys
for r in sys.argv[1:]:
    want=None; got=[]; labs=[]
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if want is None and '[ANV-ORDER] f=2 ' in l and ' sim h=' in l:
            o=re.findall(r'(lab|mex|energy)@[\d,]+:got=(\d+)\[.*?xt=([^ \]]*)',l)
            if o: 
                b=max(o,key=lambda x:int(x[1])); want=(b[0],re.findall(r'(\d+)@(\d+)',b[2]),[(k,g) for k,g,_ in o])
        m=re.search(r'\[ANV\] built (\w+) t=(\d+)',l)
        if m and int(m[2])<420:
            if m[1].endswith('mex'): got.append(int(m[2]))
            elif m[1][3:] in('lab','vp','hp','ap','sy'): labs.append(int(m[2]))
    print(r,'first',want and want[0],'| told',' '.join(f'{n}th {t}s' for n,t in want[1]) if want else None,'| stood',got[:5],'| plant',labs[:2],'|',want and want[2])

# hunts of 2:00-15:00, one per hunter and raider: how each ended by its log line, how long after it was first seen on it, and how many named the raider dead
import re,sys,collections,statistics as S
for g in sys.argv[1:]:
    C=collections.Counter(); W=collections.Counter()
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-HUNT\] f=(\d+) (\S+) (.{0,160})',l)
        if not m or not 3600<=int(m[1])<=27000: continue
        if m[2]=='end':
            r=re.sub(r'#?\d+','#',re.sub(r'\(.*?\)','',m[3].split('@t')[0])); C[re.sub(r'^# on # ','',r).strip()[:40]]+=1
        elif m[2]=='left':
            r=re.sub(r'.*?\) ','',m[3],count=1); W[re.sub(r'\d+','#',r)[:22]]+=1
    n=sum(C.values()); print(g,n,'ended:',[(k,c,f'{100*c/n:.0f}%') for k,c in C.most_common(7)]); print('   raider left alone:',W.most_common(6))

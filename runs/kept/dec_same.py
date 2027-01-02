# Whether two versions decide the same on one recorded game, and what each part costs: python -I -X utf8 runs/kept/dec_same.py <old out> <new out>
# (outs of `decide … --grep "[ANV"`; compared: builds, labs, attacks, hunts, fights)
import re,sys,collections
R=[];J=[]
for p in sys.argv[1:3]:
    K=[];S=collections.defaultdict(lambda:[0,0])
    for l in open(p,encoding='utf8',errors='replace'):
        if 'jobs ms/calls' in l:
            for n,a,b in re.findall(r'(?<!\S)([\w.]+)=(\d+)/(\d+)(?!\S)',l): S[n][0]+=int(a); S[n][1]+=int(b)
        elif re.search(r'\[ANV\] |ANV-(RAIDP|HUNT|FIGHT|EAT|FAC)\]',l) and 'ms' not in l: K.append(l.rstrip())
    R.append(K);J.append(S)
a,b=R; n=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),None)
print(len(a),len(b),'lines,','THE SAME' if a==b else 'first difference at %s\n %s\n %s'%(n,a[n][:260] if n is not None else '',b[n][:260] if n is not None else ''))
print(' '.join('%s %.1f->%.1f'%(k,J[0][k][0]/1000,J[1][k][0]/1000) for k in sorted(J[0],key=lambda k:-J[0][k][0])[:24]))

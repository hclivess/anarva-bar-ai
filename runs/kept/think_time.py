# What each of our brains spends its time on, one game minute: python -I -X utf8 runs/kept/think_time.py <run> [minute, else the last]
import re,sys
run=sys.argv[1]; T={}; J={}
for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
    if 'ANV-TIME]' not in l: continue
    f=re.search(r'\] f=(\d+)',l); t=re.search(r'@t(\d)',l)
    if not f or not t: continue
    k=(int(f[1]),t[1]); m=re.search(r'builders=(\d+).*?total=(\d+)',l)
    if m: T[k]=(int(m[1]),int(m[2]))
    if 'jobs ms/calls' in l: J[k]={n:(int(a),int(b)) for n,a,b in re.findall(r'(?<!\S)([\w.]+)=(\d+)/(\d+)(?!\S)',l)}
F=sorted({k[0] for k in T}); f=min(F,key=lambda x:abs(x/1800-float(sys.argv[2]))) if len(sys.argv)>2 else F[-1]
for t in sorted({k[1] for k in T}):
    if (f,t) in T: print('%d:%02d Player %d builders/total s %.0f/%.0f'%(f//1800,f//30%60,int(t)+1,T[f,t][0]/1000,T[f,t][1]/1000),' '.join('%s=%.1fs/%d'%(n,a/1000,b) for n,(a,b) in sorted(J.get((f,t),{}).items(),key=lambda q:-q[1][0])[:11]))

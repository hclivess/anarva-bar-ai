"""The grower's extractor upgrades: seconds told at the first [ANV-GO] of each place against seconds until an advanced extractor stands there, all es_* games with a grower, by the metal/s then"""
import re,glob,os,sys,statistics as S; os.chdir('C:/Users/cyphernormie/bar'); sys.path.insert(0,'tools'); import live
R=[];never=0
for v in sys.argv[1:]:
    L=open(f'runs/sim/{v}/g00/infolog.txt',encoding='utf8',errors='replace').read(); h=live.history('sim/'+v); K=h['kinds']; G={}; n=0; r=[]
    for m in re.finditer(r'\[ANV-GO\] f=(\d+) u=\d+ (?:arm|cor|leg)moho@(\d+),(\d+) v=\S+ t=([\d.]+)',L): G.setdefault((int(m[2]),int(m[3])),(int(m[1]),float(m[4])))
    for (x,z),(f,t) in G.items():
        if f>18*1800: continue
        up=next((a for a,s in zip(h['frames'],h['snaps']) if a>f and any(K[q[0]][0]==0 and K[q[0]][1].endswith('moho') and q[4]>=100 and abs(q[1]-x)<40 and abs(q[2]-z)<40 for q in s)),None)
        if up is None: n+=1
        else: r.append(((up-f)/30,t))
    never+=n; R+=r; print(v,len(G),'places; stood',len(r),'told median',round(S.median(a[1] for a in r)) if r else None,'true',round(S.median(a[0] for a in r)) if r else None,'never by 20:00',n)
print('all: told',round(S.median(a[1] for a in R)),'true',round(S.median(a[0] for a in R)),'true/told',round(S.median(a[0]/a[1] for a in R),1),'never',never,'of',never+len(R))

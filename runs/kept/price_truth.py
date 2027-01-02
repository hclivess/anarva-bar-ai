# The labs' fight forecast for each metal against what kinds truly did: a kind's killed for each metal lost, the geometric mean of our hand and BARb's (so who wins cancels), fighters only
import json,sqlite3,re,glob,sys,math,collections
sys.path.insert(0,'tools'); import live
C={n:(m,s,a,f,r) for n,m,s,a,f,r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air,range from unitdefs')}
fit=lambda x:x in C and C[x][1] and C[x][2] and not C[x][3] and 'com' not in x
T=collections.defaultdict(lambda:[0,0,0,0])
for g in json.load(open('runs/academy_duels.json')).values():
    for i,(w,o) in enumerate((('ours','theirs'),('theirs','ours'))):
        for k,v in g[w].items(): T[k][2*i]+=sum(C[x][0]*n for x,n in v.items() if fit(x))
        for k,v in g[o].items():
            for x,n in v.items(): T[x][2*i+1]+=n*C[x][0] if x in C else 0
def true(k):
    a,b,c,d=T[k]; m=C[k][0]
    q=[(x+m)/(y+m) for x,y in((a,b),(c,d)) if y>=8*m or x>=8*m]
    return (math.exp(sum(map(math.log,q))/2) if len(q)==2 else None,a/max(b,1),c/max(d,1),b/m,d/m)
S=collections.defaultdict(list)
for p in glob.glob('runs/kept/dec_hv_*.txt')+['runs/kept/dec_air_re.txt']:
    for l in open(p,encoding='utf8',errors='replace'):
        for x in re.findall(r'(\w+)=(-?[\d.]+)\(n=(\d+) r=[\d.]+ did=([\d.]+).*?\] dps=\d+ hp=\d+ c=(\d+) cost=\d+ fight=(-?\d+)',l):
            if fit(x[0]): S[x[0]].append((float(x[1]),float(x[3]),float(x[5])/(float(x[4])*max(float(x[2]),1))))
med=lambda q:sorted(q)[len(q)//2]; R=[]
for k,v in S.items():
    t=true(k)
    if len(v)>=8 and t[0]: R.append((C[k][0],k,med([q[2] for q in v]),med([q[1] for q in v]),med([q[0] for q in v]),t))
R.sort()
for m,k,f,d,val,t in R: print(f'{live.hum(k):12}{m:6.0f} | told fight/cost {f:5.2f} record {d:4.2f} value {val:5.2f} | true, both hands {t[0]:4.2f} (ours {t[1]:.2f} of {t[3]:.0f} lost, BARb {t[2]:.2f} of {t[4]:.0f})')
def rank(x): s=sorted(x); return [s.index(q) for q in x]
def rho(a,b):
    a,b=rank(a),rank(b); n=len(a); ma,mb=sum(a)/n,sum(b)/n
    return sum((x-ma)*(y-mb) for x,y in zip(a,b))/math.sqrt(sum((x-ma)**2 for x in a)*sum((y-mb)**2 for y in b))
print(len(R),'kinds; rank agreement with the truth: fight told',round(rho([r[2] for r in R],[r[5][0] for r in R]),2),'| with its record',round(rho([r[2]*r[3] for r in R],[r[5][0] for r in R]),2),'| value',round(rho([r[4] for r in R],[r[5][0] for r in R]),2),'| metal cost alone',round(rho([r[0] for r in R],[r[5][0] for r in R]),2))
# without the kinds that shoot aircraft first (true under 0.1 among ground fighters): is what the forecast misses bound to a fact of the kind?
Q=[r for r in R if r[5][0]>.1]
H={n:(h,s,b) for n,h,s,b in sqlite3.connect('runs/replays_deep.db').execute('select name,hp,speed,buildtime from unitdefs')}
miss=[math.log(r[5][0]/max(r[2],.05)) for r in Q]; tr=[r[5][0] for r in Q]
print(len(Q),'kinds without anti-air: fight told',round(rho([r[2] for r in Q],tr),2),'| with its record',round(rho([r[2]*r[3] for r in Q],tr),2),'| value',round(rho([r[4] for r in Q],tr),2),'| cost alone',round(rho([r[0] for r in Q],tr),2),'| (by chance, 19 times of 20 within +-%.2f)'%(1.96/math.sqrt(len(Q)-1)))
for n,x in (('reach',[C[r[1]][4] for r in Q]),('health',[H[r[1]][0] for r in Q]),('health a metal',[H[r[1]][0]/r[0] for r in Q]),('speed',[H[r[1]][1] for r in Q]),('cost',[r[0] for r in Q])): print('  ',n,': agreement with the truth',round(rho(x,tr),2),', with what the forecast misses',round(rho(x,miss),2))

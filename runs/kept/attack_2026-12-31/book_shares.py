"""Back-test of what an attack takes of its forecast (`party_does`), read from the ended ones before it in the same game (`[ANV-RAIDB]`, with its size from the same end's units): `sum` = in worth, as it is; `share` = each ended one's share counted once. Miss = sum of |told - took|; within = share of attacks (forecast 200+) told within half to twice. args: runs"""
import re,sys
like=lambda a,b:max(min(a,b),1e-9)/max(a,b,1e-9)
def summed(rows,F,P):
    def step(start,w):
        t,d=F,start
        for W,T,p in rows: t+=w(W,p)*W; d+=w(W,p)*T
        return F*d/t
    a=step(F,lambda W,p:1); b=step(a,lambda W,p:like(W,F)); return step(b,lambda W,p:like(W,F)*like(p,P))
def shared(rows,F,P):
    def step(start,w):
        t,d=1.0,start/F
        for W,T,p in rows:
            if W>0: t+=w(W,p); d+=w(W,p)*T/W
        return F*d/t
    a=step(F,lambda W,p:1); b=step(a,lambda W,p:like(W,F)); return step(b,lambda W,p:like(W,F)*like(p,P))
tot={}
for run in sys.argv[1:]:
    rows=[];ev=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?\d+) loss=(-?\d+) spot=\w+: took=(-?\d+)',l)
        if m: ev.append((float(m[3]),float(m[5]),float(m[2])))
    r={'as told':[0,0,0],'sum':[0,0,0],'share':[0,0,0]}
    for W,T,n in ev:
        if W>0:
            for k,v in (('as told',W),('sum',summed(rows,W,n)),('share',shared(rows,W,n))):
                r[k][0]+=abs(v-T)
                if W>=200 and T>0: r[k][1]+=1; r[k][2]+=0.5<=v/T<=2
        rows.append((W,T,n))
    print(run,len(ev),'attacks, took',round(sum(e[1] for e in ev)),'of',round(sum(e[0] for e in ev)),{k:(round(v[0]),f'{v[2]}/{v[1]}') for k,v in r.items()})
    for k,v in r.items():
        t=tot.setdefault(k,[0,0,0]); [t.__setitem__(i,t[i]+v[i]) for i in range(3)]
print('ALL',{k:(round(v[0]),f'{v[2]}/{v[1]}') for k,v in tot.items()})

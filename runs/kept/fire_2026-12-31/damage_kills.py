"""Damage dealt by each side and what it killed, between two minutes: from our four tapes (E 9: ours hit, E 17: theirs hit by us), on fighters only: damage as metal (share of health x cost), metal killed, kills for each damage; how many of the hit ones died, and over how many victims the damage was spread. args: <from> <to> runs"""
import sys,collections; sys.path.insert(0,'tools'); import watch,live,indicators as I
F=live.deffacts(); import sqlite3; HP=dict(sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,hp from unitdefs'))
a,b=float(sys.argv[1])*1800,float(sys.argv[2])*1800; S=collections.Counter()
for run in sys.argv[3:]:
    U,D,last,h=watch.track(run); dead={r[1]:r[0] for r in D}
    war=lambda u:u in U and U[u][2] in F and I.cls(U[u][2],F[U[u][2]])=='fighters' and not F[U[u][2]]['air']
    by=collections.Counter(); end={}
    for t in range(4):
        f=0
        for l in open(f'runs/{run}/g00/tape_{t}.txt',encoding='utf8',errors='replace'):
            if l[:2]!='E ': continue
            q=l.split()
            if q[1]=='3': f=int(q[2])
            if f>b: break
            if f<a or q[1] not in('9','17'): continue
            v,at,d=int(q[2]),int(q[3]),float(q[4])
            if war(v): by[q[1]=='9',v]+=d
    for (ours,v),d in by.items():
        k=U[v][2]; c=F[k]['cost']; s='BARb on us' if ours else 'we on BARb'
        S[s,'damage']+=c*min(d/HP[k],3); S[s,'hit']+=c; S[s,'n']+=1
        if a<=dead.get(v,1e9)<=b: S[s,'killed']+=c
for s in('we on BARb','BARb on us'):
    print(s,{k:round(S[s,k]) for k in('damage','hit','killed','n')},f"killed for each damage {S[s,'killed']/max(1,S[s,'damage']):.2f}, of the metal hit {100*S[s,'killed']/max(1,S[s,'hit']):.0f}% died")

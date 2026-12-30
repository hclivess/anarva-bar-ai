# tier 2 and above in the fighting army alive at each minute, ours and theirs, and what our labs made of each tier
import sys,sqlite3,collections
sys.path.insert(0,'tools'); import watch
c=sqlite3.connect('runs/replays_deep.db'); C={r[0]:r[1:] for r in c.execute("select name,cost_m,builder,armed,static,tl from unitdefs")}
print('tl of',{k:C[k][4] for k in('armpw','armham','armzeus','armbull','corraid','correap','armmav') if k in C})
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); L=[]
    for o,tm,k,tr in U.values():
        if k in C and C[k][2] and not C[k][3] and not C[k][1] and not k.endswith('com'): L.append((bool(o),tm,k,tr[0][0],tr[-1][0]))
    print('==',g)
    for mi in(8,10,12,14,16,18,20):
        f=mi*1800; s=[]
        for o in(True,False):
            q=[x for x in L if x[0]==o and x[3]<=f+60 and x[4]>=f-60]; a=sum(C[x[2]][0] for x in q); b=sum(C[x[2]][0] for x in q if (C[x[2]][4] or 1)>=2); s.append(f'{a:6.0f} T2+ {100*b/max(a,1):3.0f}%')
        print(f'{mi:3} ours {s[0]} | BARb {s[1]}')
    P=collections.Counter(); 
    for x in L:
        if x[0]: P['T2+' if (C[x[2]][4] or 1)>=2 else 'T1']+=C[x[2]][0]
    print('ours raised in all, metal',dict(P),'| T2+ kinds',collections.Counter(x[2] for x in L if x[0] and (C[x[2]][4] or 1)>=2).most_common(6))

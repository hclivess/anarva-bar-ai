# strong lone units in human games (deep captures): how many each kills, what it kills, what ends it; the same for our Forge log's Gunslinger beside it
import sqlite3,collections,statistics as S
d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
print('tables',[r[0] for r in d.execute("select name from sqlite_master where type='table'")])
C={r[0]:r[1:] for r in d.execute('select name,cost_m,range,speed,static,armed,tl,builder from unitdefs')}
U={}
for r in d.execute("select replay_id,u,def,team,done_f,died_f,killer_u,killer_def,dx,dz from d_unit where done_f>=0 and done_f is not null"): U[r[0],r[1]]=r
K=collections.defaultdict(list)
for k,r in U.items():
    if r[6] is not None and r[5]: K[r[0],r[6]].append(r)
for name in('armmav','corcan','armzeus','armfboy','corsumo'):
    q=[(k,r) for k,r in U.items() if r[2]==name]
    if len(q)<8: print(name,len(q),'only'); continue
    n=[len(K[k]) for k,_ in q]; m=[sum(C.get(v[2],(0,))[0] for v in K[k]) for k,_ in q]
    dead=[(k,r) for k,r in q if r[5]]; by=collections.Counter(r[7] for _,r in dead); st=sum(bool(C.get(r[7],(0,0,0,0))[3]) for _,r in dead)
    lr=[C[r[7]][1] for _,r in dead if r[7] in C]
    print(f"{name}: {len(q)} built in {len({k[0] for k,_ in q})} games | kills mean {S.mean(n):.1f}, median {S.median(n)}, most {max(n)}, 10 or more {sum(x>=10 for x in n)} | metal killed over its cost {S.mean(m)/C[name][0]:.2f}")
    print(f"   died {len(dead)}, lived {S.median([(r[5]-r[4])/30 for _,r in dead]):.0f} s (median), by a turret {100*st/len(dead):.0f}%, by something of longer range {100*sum(x>C[name][1] for x in lr)/max(len(lr),1):.0f}% | {by.most_common(6)}")

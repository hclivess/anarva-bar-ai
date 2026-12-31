"""What each part of ours traded: fighters lost and foes killed (all, and buildings alone), in metal, by the part whose walk or attack order the fighter carried last (line ranges of army.rs of 2026-12-31, raid_walk told with its caller; orders of a replay by today's code: decide --orders, at the
recorded places). python -P -X utf8 trade_by_part.py <run> <orders file> <from> <to>"""
import sys,re,bisect,sqlite3,collections
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air,speed from unitdefs')}
run,path=sys.argv[1:3]; lo,hi=float(sys.argv[3])*1800,float(sys.argv[4])*1800; fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4))
src=open('core-rs/src/brain/army.rs',encoding='utf8').read().split('\n')
def part(w):
    f,n=w.split(':'); n=int(n)
    if f!='army.rs': return {'mod.rs':'chase/micro','mend.rs':'mend','escort.rs':'escort'}.get(f,f)
    return 'hunt' if 4100<=n<5400 or 8060<=n<8120 else 'lent to an ally' if 5760<=n<5808 else 'raid' if 5400<=n<7400 else 'scout/idle' if n<8200 else 'army'
O=collections.defaultdict(list)
for l in open(path,errors='replace'):
    m=re.match(r'\[f=(-?\d+)\] \d+ (\d+) .*?~(\S+)',l)
    if m and m[3].split(':')[0]!='game.rs' and re.match(r'[a-z]+\.rs:\d+$',m[3]): O[int(m[2])].append((int(m[1]),part(m[3])))
for v in O.values(): v.sort()
def held(u,f):
    v=O.get(u,[]); i=bisect.bisect_right(v,(f,'~'))-1
    while i>=0 and v[i][1]=='chase/micro' and f-v[i][0]<1800 and i>0: i-=1
    return v[i][1] if i>=0 else 'no order'
U,D=watch.track(run)[:2]; L=collections.Counter(); K=collections.Counter(); B=collections.Counter(); X=collections.Counter()
for r in D:
    if not lo<=r[0]<hi or r[4] not in I or r[7]<100: continue
    c=I[r[4]][0]
    if r[2]:
        if fi(r[4]): L[held(int(r[1]),r[0])]+=c
    elif r[8].isdigit() and int(r[8]) in U and U[int(r[8])][0]:
        k=int(r[8]); h=held(k,r[0]) if fi(U[k][2]) else 'commander/builder'; K[h]+=c
        if not I[r[4]][6]: B[h]+=c
        if 'mex' in r[4] or 'moho' in r[4]: X[h]+=1
    elif not r[2]: K['tower or unnamed']+=c
print(run,f'{lo/1800:.0f}-{hi/1800:.0f} min'); 
for h in sorted(set(L)|set(K),key=lambda h:-L[h]): print(f'  {h:18} lost {L[h]:6.0f} killed {K[h]:6.0f} ({K[h]/L[h] if L[h] else 0:.2f}) of it buildings {B[h]:5.0f}, extractors {X[h]}')

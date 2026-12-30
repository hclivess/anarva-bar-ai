# prices of open extractor spots read before 5:00: taken (v>0) or refused (v<=0), the seconds told to stand, and what the same spot, once built within 3 min, did
import re,sys
exec(open('runs/kept/early_2026-12-30/mex_life.py').read().split("rows=[]")[0])
A=collections.Counter(); K=collections.defaultdict(list); T=collections.defaultdict(list); ex=[]
for g in sys.argv[1:]:
    try: seen,told,end=game(g)
    except Exception as e: print(g,repr(e)[:60]); continue
    done=set()
    for f,t,x,z,v,kept,h,held in told:
        if f>9000: break
        key=(t,x,z,f//900)
        if key in done: continue
        done.add(key); w='refused' if v<=0 else 'worth it'; A[w]+=1; K[w].append(kept)
        q=[a for (tt,p,r),L in seen.items() if tt==t and abs(p-x)<=1 and abs(r-z)<=1 for a in L if 0<=a[0]-f<=5400]
        if q: T[w].append((kept,min(h,(q[0][1]-q[0][0])/30)))
        if w=='refused' and len(ex)<6: ex.append((g,t,f//30,x*48,z*48,v,kept,held))
for w in A: print(w,A[w],'told median',S.median(K[w]),'| built all the same within 3 min',len(T[w]),'told',S.median([a for a,_ in T[w]] or [0]),'stood',S.median([b for _,b in T[w]] or [0]))
print(ex)

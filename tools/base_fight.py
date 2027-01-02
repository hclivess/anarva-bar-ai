"""One fight over time: our fighters' metal and theirs near a spot each 20 s, by player, what of ours is near it and elsewhere, and what
fell. It answers who came when a base was overrun.

    python -P -X utf8 tools/base_fight.py <run> <x> <z> <from min> <to min> [within=1800]
"""
import sys,collections,sqlite3,bisect
sys.path.insert(0,'tools'); import watch


def main():
    C={n:m for n,m,a,s in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,static from unitdefs') if a and not s and 'com' not in n[3:6]}
    run,X,Z,a,b=sys.argv[1],*map(float,sys.argv[2:6]); R=float(sys.argv[6]) if len(sys.argv)>6 else 1800
    U,D=watch.track(run)[:2]
    def at(u,f):
        q=u[3]; i=bisect.bisect_right([p[0] for p in q],f)-1
        return q[i] if i>=0 and (i<len(q)-1 or f-q[i][0]<=150) else None
    print('time  | ours here by player          foes here | ours on way to <2R | ours elsewhere by player')
    for f in range(int(a*1800),int(b*1800)+1,600):
        H,E,N,F=collections.Counter(),collections.Counter(),0,0
        for u in U.values():
            if u[2] not in C: continue
            p=at(u,f)
            if not p: continue
            d=((p[1]-X)**2+(p[2]-Z)**2)**.5; c=C[u[2]]
            if u[0]:
                if d<=R: H[u[1]]+=c
                elif d<=2*R: N+=c
                else: E[u[1]]+=c
            elif d<=R: F+=c
        l=sum(C.get(d[4],0)*d[7]/100 for d in D if d[2] and f-600<d[0]<=f and ((d[5]-X)**2+(d[6]-Z)**2)**.5<=R); k=sum(C.get(d[4],0)*d[7]/100 for d in D if not d[2] and f-600<d[0]<=f and ((d[5]-X)**2+(d[6]-Z)**2)**.5<=R)
        print(f"{f//1800}:{f%1800//30:02} | {dict(sorted(H.items()))} sum {sum(H.values()):.0f} v {F:.0f} | near {N:.0f} | {dict(sorted(E.items()))} | lost {l:.0f} killed {k:.0f}")


if __name__ == "__main__":
    main()

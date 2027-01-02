"""What the fighters of two versions were and how they fared, side by side: metal built, lost and killed by kind up to a minute, and what
killed ours. A unit lost while being built counts for the part built.

    python -P -X utf8 tools/mix_ab.py <until min> <runA,runA2,...> <runB,runB2,...>
"""
import sys,collections,sqlite3
sys.path.insert(0,'tools'); import live,watch


def main():
    C={n:m for n,m,a,s in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,static from unitdefs') if a and not s}
    M={n:m for n,m in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m from unitdefs')}
    T=float(sys.argv[1])*1800; R=[]
    for g in sys.argv[2:4]:
        B,L,K=collections.Counter(),collections.Counter(),collections.Counter(); J=collections.Counter()
        for run in g.split(','):
            U,D=watch.track(run)[:2]
            for i,u in U.items():
                if u[0] and u[2] in C and u[3] and u[3][0][0]<=T: B[u[2]]+=C[u[2]]
            for d in D:
                if d[0]>T: continue
                if d[2]:
                    if d[4] in C: L[d[4]]+=C[d[4]]*d[7]/100; J[d[9]]+=C[d[4]]*d[7]/100
                elif d[9] in C and d[4] in C: K[d[9]]+=C[d[4]]*d[7]/100
        R.append((B,L,K,J))
    ks=sorted(set(R[0][0])|set(R[1][0]),key=lambda k:-R[0][0][k]-R[1][0][k])[:16]
    print(f"{'':14}"+' | '.join(f"{g[:16]:16} built lost killed" for g in sys.argv[2:4]))
    for k in ks: print(f"{live.hum(k)[:13]:14}"+' | '.join(f"{'':14}{r[0][k]:7.0f}{r[1][k]:6.0f}{r[2][k]:6.0f}" for r in R))
    print('all           '+' | '.join(f"{'':14}{sum(r[0].values()):7.0f}{sum(r[1].values()):6.0f}{sum(r[2].values()):6.0f}" for r in R))
    for r in R: print('lost to:',', '.join(f"{live.hum(k) if k else '?'} {v:.0f}" for k,v in r[3].most_common(8)))


if __name__ == "__main__":
    main()

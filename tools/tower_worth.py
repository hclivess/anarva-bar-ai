"""What small towers bring: for each side the ground towers finished by the end minute by kind, their metal, the metal of enemy units they
killed (named killers only; about a fifth of deaths name none), and the towers lost. A kill is counted for the kind of the killer.

python -P -X utf8 tools/tower_worth.py <to minute> <run,run>"""
import sys,collections; sys.path.insert(0,'tools')
import watch, fights
D=fights.defs(); T=int(sys.argv[1])*1800; A=collections.defaultdict(lambda:[0,0.,0,0.,0.]); runs=sys.argv[2].split(',')
is_t=lambda n:n in D and D[n][3] and D[n][4] and D[n][1]>0 and not D[n][2]
for r in runs:
    seen=set()
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1:
            try:
                if int(p[0])>T: break
            except ValueError: pass
        elif is_t(p[1]) and int(p[6])==100:
            k=(int(p[0]),p[1],p[3],p[4])
            if k not in seen: seen.add(k); a=A[(int(p[0])<4,p[1])]; a[0]+=1; a[1]+=D[p[1]][0]
    for d in watch.track(r)[1]:
        if d[0]>T or d[4] not in D: continue
        w=D[d[4]][0]*min(d[7],100)/100
        if is_t(d[9]) and not D[d[4]][3]: a=A[(not d[2],d[9])]; a[2]+=1; a[3]+=w
        if is_t(d[4]) and d[7]>=100: A[(bool(d[2]),d[4])][4]+=1
for o in (True,False):
    S=[(k[1],a) for k,a in A.items() if k[0]==o]; tot=[sum(a[i] for _,a in S) for i in range(5)]
    print('OURS  ' if o else 'THEIRS','a game: %.1f towers, %.0f metal | killed %.1f units, %.0f metal | lost %.1f'%tuple(x/len(runs) for x in tot))
    for n,a in sorted(S,key=lambda x:-x[1][1])[:7]: print('    %-10s %3d built, %5.0f metal, killed %3d units %5.0f metal = %.2f of its price; %d lost'%(n,a[0],a[1],a[2],a[3],a[3]/max(a[1],1),a[4]))

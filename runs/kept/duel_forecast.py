# The labs' own fight sum against the duels of equal metal fought in the engine: what `decide --duel` told (the real code: blasts, dodging, reach) beside what tools/duel.py saw, marching at each other.
#   decide.exe <game> --team 0 --to 30:00 --grep "[NONE]" --duel cormort,corsumo,... > told.txt ; duel_forecast.py told.txt <duel results>...
import re,sys
N=dict(Sheldon='cormort',Mammoth='corsumo',Fatboy='armfboy',Fiend='corpyro',Sumo='corcan',Tzar='corgol'); T={}
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.search(r'\[DUEL-TOLD\] (\w+) \d+ v (\w+) \d+ left=([\d.]+)/([\d.]+) dps=(\d+)/(\d+)',l)
    if m: a,b=float(m[3]),float(m[4]); T[m[1],m[2]]=(a,b,m[5],m[6]); T[m[2],m[1]]=(b,a,m[6],m[5])
ok=n=0
for f in sys.argv[2:]:
    for l in open(f,encoding='utf8'):
        m=re.match(r'march +(\w+) against (\w+): (\d+)% left against (\d+)%',l)
        if not m or m[1] not in N or m[2] not in N: continue
        a,b,x,y=T[N[m[1]],N[m[2]]]; good=(a>b)==(int(m[3])>int(m[4])); ok+=good; n+=1
        print(f"{m[1]:8} v {m[2]:8} engine {m[3]:>3}/{m[4]:>3}  told {a*100:3.0f}/{b*100:3.0f}  fire told {x}/{y}{'' if good else '  WRONG SIDE'}")
print(ok,'of',n,'the right side')

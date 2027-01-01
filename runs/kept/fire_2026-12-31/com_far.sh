# Where a version sends the Commander on two recorded real games: args: versions
cd "$TEMP"; W=$(cd /c/Users/cyphernormie/bar; pwd -W)
for v in "$@"; do for g in v1a262:0 v1a266:2; do r=${g%:*}; t=${g#*:}; [ -s go_${v}_$r.txt ] || timeout 280 /c/Users/cyphernormie/bar/runs/sim/bin/decide_$v.exe "$W/runs/$r/g00" --team $t --to 20:00 --grep "ANV-GO" > go_${v}_$r.txt 2>/dev/null & done; done; wait
python -I -X utf8 - "$@" <<'P'
import re,math,sys
for r in('v1a262','v1a266'):
    for v in sys.argv[1:]:
        L=open(f'go_{v}_{r}.txt',encoding='utf8',errors='replace').read(); com=home=None; d=[]
        for u,k,x,z in re.findall(r'\[ANV-GO\] f=\d+ u=(\d+) (\w+)@(-?\d+),(-?\d+)',L):
            p=(int(x),int(z))
            if com is None: com,home=u,p
            if u==com: d.append((round(math.dist(home,p)),k))
        print(r,v,'orders',len(d),'over 2000:',sum(a>2000 for a,_ in d),'extractors over 2000:',sum(a>2000 and 'mex' in k for a,k in d),'over 3000:',sum(a>3000 for a,k in d),'extractors within:',sum(a<=2000 and 'mex' in k for a,k in d))
P

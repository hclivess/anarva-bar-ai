# The promise with its raid (xt=n@t*share) v what stood then: real games replayed with a given decide.exe. args: exe, run:team...
import re,sys,os,collections,statistics as S,subprocess
MEX=re.compile(r'^(arm|cor|leg)(mex|mext15|moho|amex|exploiter)'); exe=sys.argv[1]; res=collections.defaultdict(list)
for rt in sys.argv[2:]:
    n,team=rt.split(':'); team=int(team); r=os.path.abspath(f'runs/{n}/g00').replace('\\','/'); h=r+'/LuaUI/Config/live_units_hist.txt'
    if not os.path.exists(h) or not os.path.exists(r+f'/tape_{team}.txt'): continue
    o=subprocess.run([exe,r,'--team',str(team),'--to','0:03','--grep','ANV-ORDER'],capture_output=True,text=True,errors='replace'); 
    x=[l for l in (o.stdout+o.stderr).splitlines() if ' sim h=' in l and 'xt=' in l]
    if not x: print(n,'no order line'); continue
    f0=int(re.search(r'ANV-ORDER\] f=(\d+)',x[0])[1])/30; pr=[(int(a),float(b),float(c)) for a,b,c in re.findall(r'(\d+)@(\d+)\*([\d.]+)',re.search(r'xt=(\S+)',x[0])[1])]
    snaps=[];cur=None
    for l in open(h,errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)==1 and c[0].strip().isdigit():
            if int(c[0])>18000: break
            cur=collections.Counter(); snaps.append((int(c[0])/30,cur))
        elif len(c)>6 and cur is not None and MEX.match(c[1]) and c[6]=='100': cur[int(c[0])]+=1
    said=0.;last=0
    for k,t,w in pr:
        s=[c for a,c in snaps if a>=t+f0]
        if s: res[k].append((t+f0,k*w,s[0][team]))
print('n promised : by (median s) : n x share still held then : really stood (means) : games')
for k in sorted(res): v=res[k]; print(k,round(S.median(a for a,_,_ in v)),round(S.mean(b for _,b,_ in v),1),round(S.mean(c for *_,c in v),1),len(v))

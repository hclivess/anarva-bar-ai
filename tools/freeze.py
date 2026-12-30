"""Where the brain froze, per player and 5 minutes: how late its thoughts came out (frames between the frame a decision was made for
and the engine frame its log line came out in), the longest thought, idle builders and factories (`[ANV-CHECK]`, once a minute), and
the metal and energy in store against its room (`[ANV-SIM]`).

python -P -X utf8 tools/freeze.py <infolog> [...]"""
import re,sys,collections
def pct(v,p): v=sorted(v); return v[min(len(v)-1,int(len(v)*p))] if v else 0
for F in sys.argv[1:]:
    late=collections.defaultdict(list); ms=collections.defaultdict(list); ib=collections.defaultdict(list); il=collections.defaultdict(list); st=collections.defaultdict(list); en=collections.defaultdict(list); tot=collections.defaultdict(list)
    for l in open(F,errors='replace'):
        t=re.search(r'@t(\d+)\s*$',l); t=t[1] if t else '0'
        m=re.search(r'\]\[f=(\d+)\].*?\[ANV-(\w+)\] f=(\d+)',l)
        if not m: 
            m=re.search(r'\]\[f=(\d+)\].*\[ANV-CHECK\].*?idleBuilders=(\d+)/(\d+) idleFactories=(\d+)/(\d+)',l)
            if m:
                k=(t,int(m[1])//9000*5)
                if int(m[3]): ib[k].append(int(m[2])/int(m[3]))
                if int(m[5]): il[k].append(int(m[4])/int(m[5]))
            continue
        k=(t,int(m[1])//9000*5)
        if m[2] in('GO','PICK','COMMAND','DECIDE','RAIDP'): late[k].append(int(m[1])-int(m[3]))
        if m[2]=='SLOW':
            s=re.search(r' ms=(\d+)',l)
            if s: ms[k].append(int(s[1]))
        if m[2]=='TIME':
            s=re.search(r' total=(\d+)',l)
            if s: tot[k].append(int(s[1]))
        if m[2]=='SIM':
            s=re.search(r' m=([\d.]+)/(\d+) e=([\d.]+)/(\d+)',l)
            if s: st[k].append(float(s[1])/max(float(s[2]),1)); en[k].append(float(s[3])/max(float(s[4]),1))
    print('==',F.split('runs/')[-1][:40])
    a=lambda v:100*sum(v)/len(v) if v else 0
    for k in sorted(st): print('t%s %2d min: late median %d, 95%% %d, worst %d frames | thoughts over 33 ms %d, longest %d ms, %d ms a minute | idle builders %.0f%%, factories %.0f%% | store metal %.0f%%, energy %.0f%% full'%(k[0],k[1],pct(late[k],.5),pct(late[k],.95),max(late[k] or [0]),sum(x>33 for x in ms[k]),max(ms[k] or [0]),sum(tot[k])/max(len(tot[k]),1),a(ib[k]),a(il[k]),a(st[k]),a(en[k])))

import sys,re,collections,os,statistics as st; sys.path.insert(0,'tools')
import watch,sqlite3
s={n:c for n,c,v in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,speed from unitdefs') if not v}
T=os.environ['TEMP']
for v in('new','raze'):
    R=collections.defaultdict(list); hunts=units=0
    for run in('v1a242','v1a234'):
        kill=collections.defaultdict(list)
        for d in watch.track(run)[1]:
            if d[2] and d[4] in s and str(d[8]).isdigit(): kill[int(d[8])].append((d[0],s[d[4]]))
        for t in(0,2):
            done={}
            for l in open(f'{T}/dz_{v}_{run}_{t}.txt',errors='replace'):
                m=re.search(r'\[ANV-HUNT\] f=(\d+) (left )?(\w+) #(\d+) at .*?(?: n=(\d+)).*parts=\[([^\]]+)\]',l)
                if not m: continue
                f=int(m[1]); rid=int(m[4]); p=[float(x) for x in m[6].split(',')]; sent=m[2] is None
                if sent: hunts+=1; units+=int(m[5])
                if (rid,sent) in done and f-done[rid,sent]<3600: continue
                done[rid,sent]=f; R[sent].append((p[3],sum(c for g,c in kill[rid] if f<g<=f+9000)))
    print({'new':'OLD RULE','raze':'NEW RULE'}[v],'hunts',hunts,'units sent',units,{('sent' if k else 'left'):'n %d told %d razed in 5 min %d'%(len(x),st.mean(a for a,b in x),st.mean(b for a,b in x)) for k,x in R.items()})

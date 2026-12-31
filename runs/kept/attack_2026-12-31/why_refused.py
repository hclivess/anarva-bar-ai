"""Each look that sent nobody, 8-16 min: why its largest goal was refused, and which part of the price was the biggest. args: runs"""
import re,sys,collections,statistics as st
for run in sys.argv[1:]:
    c=collections.Counter(); big=collections.Counter(); own=[]; al=[]; ratio=[]; share=[]; size=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) none:(.*)',l)
        if not m or not 14400<=int(m[1])<=28800 or 'largest=' not in m[2]: continue
        r=m[2]; h=r.split('largest=')[1]
        q=re.search(r'pool=(\d+)\+(\d+)',r)
        if q: own.append(int(q[1])); al.append(int(q[2]))
        if ' lose' in h[:120]:
            c['would lose']+=1
            k=re.search(r'us=(\d+) them=(\d+)',h[:200])
            if k: ratio.append(int(k[1])/max(1,int(k[2])))
        elif 'held=inf' in h: c['held inf']+=1
        elif 'v=-' in h:
            c['costs more than it takes']+=1
            g=lambda k:float((re.search(k+r'=([\d.]+)',h) or [0,0])[1])
            w=re.search(r'worth=([\d.]+)/([\d.]+)',h)  # after the side's record / by the forecast (which already counts `fell`, a gain)
            if w:
                W,G,Lo,He=float(w[1]),float(w[2]),g('loss'),g('held'); share.append(W/max(1,G)); size.append(int(re.match(r'.*?(\d+) for',h)[1]) if re.search(r'\d+ for',h) else 0)
                big['pays if the forecast is believed' if G>Lo+He else 'does not pay even so']+=1
        else: c['other: '+re.sub(r'[\d.()-]+','#',h[:60])]+=1
    print(run,dict(c.most_common(6)),'|',dict(big),'| gain left after the record (median)',round(st.median(share),3) if share else '-','party (median)',st.median(size) if size else '-','| fighters weighed own+allies (median)',st.median(own) if own else '-',st.median(al) if al else '-','| would lose: ours/theirs median',round(st.median(ratio),2) if ratio else '-')

# How many extractor upgrades the growing player has under way at once (looks with one or more, 8:00-20:00), and how long one takes. From the capture: unfinished ones standing
import sys,collections,statistics as st; sys.path.insert(0,'tools'); import live
for run in sys.argv[1:]:
    d=live.history(run); K=d['kinds']; C=collections.Counter(); first={}; done=[]
    for f,rows in zip(d['frames'],d['snaps']):
        n=0
        for r in rows:
            t,k=K[r[0]][0],K[r[0]][1]
            if t==0 and k in('armmoho','cormoho','legmoho'):
                key=(r[1],r[2])
                if r[4]<100: n+=1; first.setdefault(key,f)
                elif key in first and first[key]: done.append((f-first[key])/30); first[key]=None
        if 14400<=f<=36000 and n: C[n]+=1
    tot=sum(C.values()) or 1
    print(run,'looks by number under way:',{k:f'{100*v/tot:.0f}%' for k,v in sorted(C.items())},'seconds from frame to finished: median %.0f, longest %.0f (%d)'%(st.median(done),max(done),len(done)) if done else '')

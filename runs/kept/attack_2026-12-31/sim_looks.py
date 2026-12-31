"""Practice 4v4s: scouts sent and dead to 10 min by kind, first factory of theirs known, raids by goal kind. args: seeds versions.."""
import re,sys,os,collections
for s in sys.argv[1].split(','):
    for v in sys.argv[2:]:
        d=f'runs/sim/es_{v}_{s}/g00'; sent=collections.Counter(); died=n=0; labs=[]; goals=collections.Counter(); last=0
        for i,fn in enumerate(['infolog.txt','infolog_t1.txt','infolog_t2.txt','infolog_t3.txt']):
            if not os.path.exists(f'{d}/{fn}'): continue
            for l in open(f'{d}/{fn}',encoding='utf8',errors='replace'):
                m=re.search(r'\[ANV-(SCOUT|RAIDP)\] f=(\d+) (.*)',l)
                if not m: continue
                f=int(m[2]); last=max(last,f)
                if m[1]=='RAIDP':
                    q=re.match(r'sent n=\d+ of \d+ to \S+ v=\S+ (\w+)',m[3])
                    if q: goals['extractor' if 'mex' in q[1] or 'moho' in q[1] else 'plant' if re.search('(lab|vp|ap|hp|sy|gant)$',q[1]) else 'other']+=1
                    continue
                if f<18000:
                    q=re.match(r'send (\w+)#',m[3])
                    if q: sent[q[1]]+=1
                    if m[3].startswith('end'): n+=1; died+=' dead at' in m[3]
                q=re.match(r'end .* labs=(\d+)',m[3])
                if q and int(q[1])>0: labs.append(round(f/1800,1))
        print(v,s,'to',round(last/1800,1),'| sent to 10:00',sum(sent.values()),sent.most_common(5),'| ended',n,'dead',died,'| looks that saw a lab, min:',sorted(labs)[:5],'| raids',dict(goals))

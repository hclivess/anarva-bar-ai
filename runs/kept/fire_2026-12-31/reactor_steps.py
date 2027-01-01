# The growing player's first reactor step by step: first advanced builder out, first weighed, first picked, built; energy then. `<version> <starts>`
import re,sys,os
T=lambda f:f'{f//1800}:{f%1800//30:02d}' if f else '-'
for v in sys.argv[2:]:
  for s in sys.argv[1].split(','):
    p=f'runs/sim/es_{v}_{s}/g00/infolog.txt'
    if not os.path.exists(p): continue
    t=open(p,encoding='utf8',errors='replace').read().splitlines()
    fr=lambda l:int((re.search(r'\bf=0*(\d+)',l.split(']',2)[-1]) or re.search(r'f=0*(\d+)',l))[1])
    R=r'(arm|cor|leg)(ck)?fus'
    con=next((int(m[2])*30 for l in t for m in [re.search(r'\[ANV\] built ((?:arm|cor|leg)ac[kva]) t=(\d+)s',l)] if m),0)
    seen=next((fr(l) for l in t if re.search(R+r'\b',l) and re.search(r'ANV-(DECIDE|BELOW|PICK)\]',l)),0)
    below=sum(1 for l in t if 'ANV-BELOW]' in l and re.search(R+'@',l))
    pick=next((fr(l) for l in t if 'ANV-PICK]' in l and re.search(r'energy:'+R+'@',l)),0)
    done=next((int(m[2])*30 for l in t for m in [re.search(r'\[ANV\] built ('+R+r') t=(\d+)s',l)] if 0),0)
    for l in t:
        m=re.search(r'\[ANV\] built (?:arm|cor|leg)(?:ck)?fus t=(\d+)s',l)
        if m: done=int(m[1])*30;break
    # what the advanced builders were given between their birth and the pick
    jobs={}
    for l in t:
        m=re.search(r'ANV-PICK\] f=(\d+) .*?\| (\w+):(\w+)@',l)
        if m and con and con<=int(m[1])<=(pick or 36000) and re.search(r'(moho|fus|mmkr|ageo|alab|nanotc|flak|brtha|amb|hlt)',m[3]): jobs[m[3]]=jobs.get(m[3],0)+1
    print(v,s,'adv builder',T(con),'weighed',T(seen),'turned down',below,'picked',T(pick),'built',T(done),jobs)

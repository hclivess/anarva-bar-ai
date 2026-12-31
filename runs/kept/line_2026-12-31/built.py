"""Extractors finished, lost, and constructors lost by side, 0-10 and 10-20 min. args: runs"""
import sys,re,collections
sys.path.insert(0,'tools'); import watch
for run in sys.argv[1:]:
    D=watch.track(run)[1]; S={}; f=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4: f=int(re.search(r'\d+',l)[0]); S[f]=[0,0]
        elif 'mex' in c[1] and float(c[6])>=100: S[f][int(c[0])>3]+=1
    at=lambda m:S[max(x for x in S if x<=m*1800)]
    for a,b in((0,10),(10,20)):
        lost=[sum(1 for d in D if d[2]==o and 'mex' in d[4] and d[7]>=100 and a*1800<=d[0]<b*1800) for o in(True,False)]
        con=[sum(1 for d in D if d[2]==o and d[4] in('legck','legcv','legca','legch','legotter','corck','corcv','corca','corch','cormuskrat','armck','armcv','armca','armch','armbeaver') and a*1800<=d[0]<b*1800) for o in(True,False)]
        s,e=(at(a) if a else [0,0]),at(b)
        print(run,f'{a}-{b}: built ours {e[0]-s[0]+lost[0]} theirs {e[1]-s[1]+lost[1]} | lost {lost[0]} v {lost[1]} | constructors lost {con[0]} v {con[1]}')

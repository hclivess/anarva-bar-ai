"""The grower's buildings and builders finished by a minute: python built_kinds.py <minute> ha_1 pd_1 ..."""
import re,sys
for v in sys.argv[2:]:
    L=open(f'C:/Users/cyphernormie/bar/runs/sim/es_{v}/g00/infolog.txt',encoding='utf8',errors='replace').read(); t=lambda k:[int(x) for x in re.findall(r'\[ANV\] built %s t=(\d+)s'%k,L) if int(x)<60*int(sys.argv[1])]
    print(v,' '.join(f'{k[3:]}:{len(t(k))}' for k in('armfark','armack','armaca','armck','armca','armwin','armsolar','armadvsol','armmakr','armmoho','armmex','armnanotc','armfus')),'lab',[f'{x//60}:{x%60:02d}' for x in t('armalab')[:1]])

"""Radar buildings of our side that fell: when, where, by what: python -P -X utf8 radar_fate.py <run>"""
import os,sys; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import live
R=live.track_deaths(sys.argv[1]); R=R['rows'] if isinstance(R,dict) else R
for f,t,k,x,z,b,kt,kk in (r[:8] for r in R):
    if t<4 and k.endswith('rad') and b>=100: print(f'{f//1800}:{f//30%60:02d} T{t} {k} ({x:.0f},{z:.0f}) by T{kt} {kk}')

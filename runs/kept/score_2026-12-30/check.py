# the score itself against the 224 real games: read to minute T only, does it tell the end? area (tools/score.py's form) beside the last minute alone; kill share for comparison
import json,sys
exec(open('runs/kept/score_2026-12-30/calib.py').read().split('sh=lambda')[1].join(['sh=lambda','']).split("F={")[0])
src=open('runs/kept/score_2026-12-30/calib.py').read(); import math; exec(src[src.index('def rk'):src.index('for nm,sel')])
G=json.load(open('runs/kept/score_2026-12-30/games.json'))
m3=lambda s:sum(sh(s[0][i],s[1][i]) for i in range(3))/3
for nm,n in(('1v1',2),('4v4',8)):
    for T in(8,10,12,15):
        q=[x for x in G if x['n']==n and str(T) in x['M'] and x['end']>T+1]
        A=[sum(m3(x['M'][str(i)]) for i in range(1,T+1) if str(i) in x['M'])/T for x in q]; P=[m3(x['M'][str(T)]) for x in q]; K=[sh(x['M'][str(T)][0][4],x['M'][str(T)][1][4]) for x in q]
        w=[x['won'] for x in q]; o=[out(x) for x in q]
        print(nm,T,'n',len(q),'| area',f'{auc(A,w):.2f}/{sp(A,o):+.2f}','| last minute',f'{auc(P,w):.2f}/{sp(P,o):+.2f}','| kills',f'{auc(K,w):.2f}/{sp(K,o):+.2f}')

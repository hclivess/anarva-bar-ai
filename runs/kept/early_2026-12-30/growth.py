# where a 4v4 winner's metal income grows 8:00-14:00: extractors, advanced extractors, converters alive and energy, a player; beside ours in real games
import sqlite3,collections,statistics as S,sys,re
d=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True); d.execute("attach 'file:runs/replays_deep.db?mode=ro' as x")
W=[(r[0],r[1]) for r in d.execute("select t.replay_id,t.team from teams t join replays r on r.id=t.replay_id where r.format='4v4' and t.won=1")]
U=collections.defaultdict(list)
for rid,t,k,b,x in d.execute("select u.replay_id,u.team,u.def,u.done_f,u.died_f from x.d_unit u join replays r on r.id=u.replay_id where r.format='4v4' and u.done_f>=0 and u.done_f is not null"): U[rid,t].append((k,b,x or 10**9))
kind=lambda k:'moho' if re.search(r'moho$|^legmoho|mohom',k) else 'mex' if re.search(r'mex',k) else 'conv+' if re.search(r'mmkr$|mmkr|adveconv',k) else 'conv' if re.search(r'makr$|mkr$|econv',k) else 'nano' if 'nanotc' in k else 'con2' if re.search(r'^(arm|cor|leg)(ack|acv|aca)$',k) else 'con1' if re.search(r'^(arm|cor|leg)(ck|cv|ca|ch)$',k) else None
print('winners, a player:   m_inc mex_inc | alive')
for mi in(6,8,10,12,14,16):
    q=d.execute("select avg(s.m_inc),avg(s.mex_inc),avg(s.e_inc),count(*) from stats s join teams t on t.replay_id=s.replay_id and t.team=s.team join replays r on r.id=s.replay_id where r.format='4v4' and t.won=1 and s.minute=?",(mi,)).fetchone()
    n=collections.Counter(); alive=[w for w in W if U[w]]
    for w in alive:
        for k,b,x in U[w]:
            if b<=mi*1800<x and kind(k): n[kind(k)]+=1
    print(f'{mi:3} {q[0]:5.1f} {q[1] or 0:5.1f} e{q[2]:5.0f} n{q[3]} |',{k:round(v/len(alive),1) for k,v in sorted(n.items())})
for g in sys.argv[1:]:
    print('ours',g,'a player, buildings alive'); f=None; H={}
    for l in open(f'runs/{g}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)==1 and c[0].strip().isdigit(): f=int(c[0]); H.setdefault(f,collections.Counter()); continue
        if f is not None and len(c)>6 and int(c[0])<4 and c[6]=='100' and kind(c[1]): H[f][kind(c[1])]+=1
    for mi in(6,8,10,12,14,16):
        k=min(H,key=lambda a:abs(a-mi*1800)); print(f'{mi:3}',{a:b/4 for a,b in sorted(H[k].items())})

# where the page's first look at a game goes: python -P -X utf8 page_cost.py <run>
import sys,cProfile,pstats,io,time; sys.path.insert(0,'tools'); import live
def prof(name,f):
    pr=cProfile.Profile(); t=time.time(); pr.enable()
    try: r=f()
    except Exception as e: r=None; print('ERR',repr(e)[:200])
    pr.disable(); st=pstats.Stats(pr); sq=sum(v[2] for k,v in st.stats.items() if 'sqlite3' in str(k))
    print(f'{name}: {time.time()-t:.1f} s, in sqlite {sq:.1f}')
    for k,v in sorted(st.stats.items(),key=lambda x:-x[1][2])[:6]: print('   own',round(v[2],1),'calls',v[0],str(k[0])[-28:],k[2])
    here=[(v[3],k) for k,v in st.stats.items() if 'bar\\tools' in str(k[0])]
    for c,k in sorted(here,reverse=True)[1:12]: print('   with callees',round(c,1),str(k[0])[-18:],k[1],k[2])
prof('data, all of it',lambda: live.data(sys.argv[1],wait=True))

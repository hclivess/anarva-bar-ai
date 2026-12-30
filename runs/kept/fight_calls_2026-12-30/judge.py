import os,re,pickle,numpy as np
T=os.environ['TEMP']; X=pickle.load(open(T+'/'+os.environ.get('PK','lan.pkl')+'','rb')); F={}
for l in open(os.environ.get('FT',T+'/ft.txt'),encoding='utf8',errors='replace'):
    m=re.search(r'\[ANV-FT\] (\d+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)',l)
    if m: F[int(m[1])]=[float(x) for x in m.groups()[1:]]
Z=[]
for i,x in enumerate(X):
    a,b=x[2][0]/x[3][0],x[2][1]/x[3][1]
    if (a>=.5)!=(b>=.5) and i in F: Z.append((x,b>=.5,F[i]))
w=np.array([z[1] for z in Z]); m=np.array([np.log(z[0][3][0]/z[0][3][1]) for z in Z]); near=abs(m)<np.log(1.5)
def lo(v,w):
    f=lambda k:np.mean(np.log1p(np.exp(-k*v*np.where(w,1,-1)))); return min((f(k),k) for k in np.linspace(0,4,161))
val=lambda L,p,g:np.log(np.mean([a*b*(r/400)**(2*g) for a,b,r,*_ in L])*len(L)**p)
C={'metal alone':m,'Anarva force_of':np.array([np.log((z[2][0]+1)/(z[2][1]+1)) for z in Z]),'square law, no range':np.array([val(z[0][0],2,0)-val(z[0][1],2,0) for z in Z])/2,'square law x range':np.array([val(z[0][0],2,1)-val(z[0][1],2,1) for z in Z])/2}
print(len(Z),'decided fights,',near.sum(),'near even in metal')
for k,v in C.items():
    s,q=lo(v,w); s2,_=lo(v[near],w[near]); print('%-22s right %.0f%% loss %.3f (best steepness %.2f) | near even right %.0f%% loss %.3f | spread %.2f'%(k,100*np.mean((v>0)==w),s,q,100*np.mean(((v>0)==w)[near]),s2,v.std()))
# which side does it over-rate: the cheap one?
av=np.array([np.log(np.mean([q[3] for q in z[0][0]])/np.mean([q[3] for q in z[0][1]])) for z in Z]); v=C['Anarva force_of']; s=np.where(w,1,-1)
for n,t in(('dearer units on side 0',av>.25),('cheaper',av<-.25)): print(n,t.sum(),'fights: Anarva gave side 0 the win %.0f%%, it won %.0f%%'%(100*np.mean(v[t]>0),100*np.mean(w[t])))

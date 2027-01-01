"""Metal a builder has gained after T minutes of raising one kind of generator, all its energy through Energy Converters (70 energy -> 1 metal),
less all it cost: python energy_to_metal.py [wind]. A converter for each 70 energy/s is charged (1 metal, 1,150 energy, 2,600 work, its seconds the builder's too)"""
import sys
W=float(sys.argv[1]) if len(sys.argv)>1 else 10.6
K={'turbine':(W,40,175,1600),'Solar':(20,155,0,2600),'Adv. Solar':(80,350,5000,7950)}
for bp in(80,300):
  for T in(5,10,15,20,30):
    o=[]
    for k,(er,m,e,w) in K.items():
        c=er/70; step=(w+c*2600)/bp+2; n=int(T*60/step)
        made=sum((T*60-i*step)*er/70 for i in range(1,n+1)); cost=n*(m+c*1+(e+c*1150)/70)
        o.append(f'{k} {made:.0f}-{cost:.0f}={made-cost:+.0f}')
    print(f'power {bp}, {T} min:',' | '.join(o))

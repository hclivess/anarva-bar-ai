"""Energy made so far by one builder (power 80) on a row of turbines against Solars, for the same metal a second or plenty: python energy_sooner.py [wind]"""
import sys
W=float(sys.argv[1]) if len(sys.argv)>1 else 10.6
K={'turbine':(W,40,1600),'Solar':(20,155,2600),'Adv. Solar':(80,350,7950)}
for inc in(1e9,2.0,1.0):
    print('metal a second for this builder:', 'plenty' if inc>1e6 else inc)
    for k,(er,m,w) in K.items():
        step=max(w/80,m/inc)+(2 if k=='turbine' else 3)
        made=lambda T:sum(er*(T-i*step) for i in range(1,int(T/step)+1))
        up=lambda T:er*int(T/step)
        print(f'  {k:10} first up {step:4.0f} s | energy/s after 60/120/240 s: {up(60):4.0f} {up(120):4.0f} {up(240):4.0f} | made in all: {made(60):6.0f} {made(120):6.0f} {made(240):6.0f} | metal spent by 240 s {int(240/step)*m}')

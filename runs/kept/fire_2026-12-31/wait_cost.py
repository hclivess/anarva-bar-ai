"""What a shortage costs in metal until it is filled, by kind: the metal paid + the energy paid + the metal not spent for want of energy. python wait_cost.py [wind]"""
import sys
W=float(sys.argv[1]) if len(sys.argv)>1 else 10.6
K={'turbine':(W,40,175,1600),'Solar':(20,155,0,2600),'Adv. Solar':(80,350,5000,7950)}
worth=640/9000   # metal held up by one missing energy: an upgrade's 640 metal need 9,000
for short in(20,80,200):
  for inc,bp in((1e9,80),(1e9,400),(3.0,80)):
    out=[]
    for k,(er,m,e,w) in K.items():
        step=max(w/bp,m/inc)+2; left=short; lost=0; n=0
        while left>0: lost+=left*step*worth; left-=er; n+=1
        out.append(f'{k} x{n}: {n*m} + {n*e*worth:.0f} energy + {lost:.0f} waiting = {n*m+n*e*worth+lost:.0f} ({n*step:.0f} s)')
    print(f'short {short}, build power {bp}, metal', 'there' if inc>1e6 else f'{inc}/s','|',' | '.join(out))

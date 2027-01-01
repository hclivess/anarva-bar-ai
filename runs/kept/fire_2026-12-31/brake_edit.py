# a producer is weighed by the balance once it is repaid, whatever the metal store holds (trial gz). Anchors looked up before writing
p='core-rs/src/brain/econ.rs'; s=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in s else '\n'; s=s.replace('\r\n','\n')
def cut(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:90]); s=s.replace(a,b)
i=s.index("            let low = |draws: &[&EDraw]| {\n"); j=s.index("            // - but with the metal store full, the shortage its draw makes costs nothing"); k=s.index("            let end = |draws: &[&EDraw]| {",j)
assert i<j<k and j-i<900 and k-j<1700
s=s[:i]+"""            // - by the balance once it has paid its price back, more with it than without, as a player weighs a Fusion. Held by the
            // lowest point, a big one's own draw always deepened it: Fusions of team 5 were short 36-140 at 57-110 s at every look
            // from 17:00 to 23:00, never begun (the 5v5 on Supreme Isthmus, 2026-12-20), and with metal to spare alone excepted the one
            // of us who grows was refused an Advanced Fusion 127 times and a Fusion 77 times from 16:00 to 20:00, once for 146 at 97 s
            // with 2,629 in store; its energy stood at 2,900 a second from 24:00 to 28:00 where Liduric's went from 8,233 to 17,432
            // (practice game el_gy_1, T0)
"""+s[k:]
cut("if repaid_first(secs, total, make, answer) || if full { end(&all) >= end(&without) } else { low(&all) >= low(&without) } {","if repaid_first(secs, total, make, answer) || end(&all) >= end(&without) {")
open(p,'w',encoding='utf8',newline='').write(s.replace('\n',nl)); print('written')

# after roles_edit.py: who holds a place answers no call from elsewhere
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[("""        let idle: Vec<(i32, Vec3, i32)> = (self.army.members.iter())
""","""        // Who holds a place on the front leaves it for no base it doesn't reach from there: the guard that hunts answers those. At 14:49 65
        // were called from the front for 7 foes, 86 s away, and 15% of that army stood there two minutes later, 62% before (es_of_1)
        let ours = foes.iter().any(|x| self.at_post(x.1));
        let idle: Vec<(i32, Vec3, i32)> = (self.army.members.iter())
            .filter(|_| ours)
""")]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:80])
for a,b in R: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)

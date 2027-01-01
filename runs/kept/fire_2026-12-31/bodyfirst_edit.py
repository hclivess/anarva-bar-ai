# after freehunt_edit.py: what comes to a held place is the body's, not single hunters'
p='core-rs/src/brain/army.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[("""            .filter(|(id, _, _)| !self.army.hunt.values().any(|h| h == id))
            .filter(|(id, _, _)| !(at_ally""","""            .filter(|(id, _, _)| !self.army.hunt.values().any(|h| h == id))
            // What comes to the place our body holds is met by the body (`intercept`), not by a few at a time. From 10:00 to 20:00 444 of
            // 921 hunters went out against raiders there (practice game es_oc_1), while 1 to 6 units held the place: at 12:01 16 Blitzes and
            // 7 Maces fell there one after another, 3,760 metal for 1,276
            .filter(|(_, p, _)| self.army.hold_at.is_none() || !self.at_post(*p))
            .filter(|(id, _, _)| !(at_ally"""),
("goes after any. Single hunters aren't held to it: held","goes after any. Single hunters go after all the others: held")]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:80])
for a,b in R: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)

def ed(p,E):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in E: assert s.count(a)==1,(p,s.count(a),a[:70])
    for a,b in E: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
ed('docs/wiki/army.md',[(", nor longer than until those there win against all that meets them from there on (`sets_off`; v1a268 stood six minutes for one Telchine)","")])
import re
p='docs/wiki/how-it-decides.md'; s=open(p,encoding='utf8',newline='').read(); s2=re.sub(r"\| Going on from a stop \|[^\n]*\n","",s); assert s2!=s; open(p,'w',encoding='utf8',newline='').write(s2)
p='docs/wiki/logs.md'; s=open(p,encoding='utf8',newline='').read(); s2=re.sub(r"\| `\[ANV-RAIDP\] f=… enough` \|[^\n]*\n","",s); assert s2!=s; open(p,'w',encoding='utf8',newline='').write(s2)
ed(p,[("with the reason at the end, once per change of reason, for the largest group","with the reason at the end, once per change of reason and again when the group grew, for the largest group"),
("the metal of our buildings inside a radar of ours over all of it","the metal of our buildings inside a radar of ours over all of it (`ground=` is the share of the whole map our side's radars light: 95 % of the buildings stood on radar in v1a268, and 33-41 % of the ground at 12:00-26:00)")])

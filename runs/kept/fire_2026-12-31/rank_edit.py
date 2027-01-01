# a lab's unit ranked by its worth a metal alone (rank.patch of 2026-12-30 on today's code; trial ha). Anchors looked up before writing
import re
p='core-rs/src/brain/command.rs'; s=open(p,encoding='utf8',newline='').read(); nl='\r\n' if '\r\n' in s else '\n'; s=s.replace('\r\n','\n')
patch=open('runs/kept/rank_2026-12-30/rank.patch',encoding='utf8').read().replace('\r\n','\n')
add=[l[1:] for l in patch.split('\n') if l.startswith('+') and not l.startswith('+++')]
fn='\n'.join(add[:add.index('mod rank_tests {')]); end=next(i for i,l in enumerate(add) if l=='}' and i>add.index('mod rank_tests {'))
fn='\n'.join(add[:end+1])+'\n\n'
pairs=[("let row = work.entry((def, (vpm / left).to_bits())).or_insert((vpm / left,","let key = rank(vpm, left, w.mobile);\n            let row = work.entry((def, key.to_bits())).or_insert((key,"),
("on.push((vpm / left, draw, o.id, cmd));","on.push((rank(vpm, left, d.mobile), draw, o.id, cmd));")]
for a,_ in pairs: assert s.count(a)==1,(s.count(a),a)
m=re.search(r'^(?:#\[cfg\(test\)\]\n)?(?:mod|impl|pub fn|fn) ',s,re.M); assert m
i=s.index('\nimpl Brain {')+1
# above the comment that belongs to the impl block, if any
while s[:i].rstrip('\n').split('\n')[-1].startswith('//'): i=s[:i-1].rfind('\n')+1
for a,b in pairs: s=s.replace(a,b)
s=s[:i]+fn+s[i:]
open(p,'w',encoding='utf8',newline='').write(s.replace('\n',nl)); print('written')

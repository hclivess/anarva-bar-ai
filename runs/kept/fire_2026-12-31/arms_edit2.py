# Edit: the store's energy is counted once in what can be made in time (`Eco::e_left` holds it already)
p='core-rs/src/brain/team.rs'; s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read()
a='eco.e_cur + eco.e_left(warn).max(0.0) * warn]'; assert s.count(a)==1
open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace(a,'eco.e_left(warn) * warn]'))

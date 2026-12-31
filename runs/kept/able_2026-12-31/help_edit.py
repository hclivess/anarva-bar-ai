p='core-rs/src/brain/econ.rs'; t=open(p,encoding='utf8',newline='').read()
def r(a,b):
    global t
    assert t.count(a)==1,a; t=t.replace(a,b)
r(".filter(|(f, _)| f.who == super::sim::WHO_LAB && f.m > 0.0)",".filter(|(f, _)| f.left.is_infinite() && f.m > 0.0)")
r("    /// what our standing labs spend a second in the forecast, metal and energy (metal-eq): the rest is our builders'","    /// what goes into our standing labs' units a second in the forecast, metal and energy (metal-eq), by the labs and all who\n    /// help them (the draws without an end): the rest is our builders'")
open(p,'w',encoding='utf8',newline='').write(t)

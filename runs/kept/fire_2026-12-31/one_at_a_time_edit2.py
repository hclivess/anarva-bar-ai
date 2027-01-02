def go(p,subs):
    s=open(p,encoding='utf-8',errors='surrogateescape',newline='').read(); c='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs: assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf-8',errors='surrogateescape',newline='').write(s.replace('\n','\r\n') if c else s)
go('core-rs/src/brain/econ.rs',[('''        // - and those with nothing to do by then help it, as many as it takes to spend the metal as it comes: any builder helps with what
        // only an advanced one begins.''','''        // - and those there by then that can't begin it help it, as many as it takes to spend the metal as it comes (two that both can are
        // each on a job of their own sooner than on one together, for the walks).'''),
('''(0..free.len()).filter(|&k| k != i && free[k] <= there).collect();''','''(0..frees.len()).filter(|&k| k != i && x.build > 0.0 && free[k] <= there && !able(frees[k].2, x.opt)).collect();'''),
('''            power += frees.get(k).map_or(1.0, |f| f.3);''','''            power += frees[k].3;''')])
go('core-rs/src/brain/jobs/nano.rs',[('''rank(l.value / d.cost_m, 1.0, false)''','''rank(self.per_metal(d, l.face), 1.0, false)''')])

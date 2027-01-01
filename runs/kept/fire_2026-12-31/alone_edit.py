p='core-rs/src/brain/econ.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[("""        let secs = |p: f32| x.secs * power(cv) / p.max(f32::EPSILON);
        let alone = free[b] + secs(power(kind(b)));
""","""        //   Alone it takes the job's own seconds, whatever its kind: most of them are the walk, which power doesn't shorten. Scaled by
        //   power, the Commander's jobs read a quarter as long and fewer first constructors were worth making (practice pd: the
        //   grower's metal at 20:00 129, 94 and 103 for 170, 133 and 204)
        let secs = |i: usize| x.secs * power(kind(b)) / (power(kind(b)) + power(kind(i))).max(f32::EPSILON);
        let alone = free[b] + x.secs;
"""),
("            .filter(|&i| free[i].max(free[b]) + secs(power(kind(b)) + power(kind(i))) < alone);","            .filter(|&i| free[i].max(free[b]) + secs(i) < alone);"),
("            Some(i) => (i, free[i].max(free[b]), secs(power(kind(b)) + power(kind(i)))),\n            None => (b, free[b], secs(power(kind(b)))),","            Some(i) => (i, free[i].max(free[b]), secs(i)),\n            None => (b, free[b], x.secs),")]
for a,b in R: assert s.count(a)==1,(s.count(a),a[:80])
for a,b in R: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)

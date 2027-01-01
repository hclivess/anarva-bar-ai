import sys
p=(sys.argv[1] if len(sys.argv)>1 else '.')+'/core-rs/src/brain/army.rs'
s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
E=[("let mut stay = |why: &'static str| {\n                if stays.as_ref().is_none_or(|s| count > s.0) {\n                    stays = Some((count, why, said.clone()));",
"let mut stay = |why: &'static str, sums: String| {\n                if stays.as_ref().is_none_or(|s| count > s.0) {\n                    stays = Some((count, why, said.clone() + &sums));"),
('stay("those at hand win");','stay("those at hand win", String::new());'),
('stay("lost with the party too");','stay("lost with the party too", String::new());'),
('            stay(if ours_go { "the goal takes more" } else { "costs more than it saves" });',
'''            // (with what it weighed: v1a268 20:09 said "costs more than it saves" of 17 foes in the base, and not what either came to)
            let sums = format!(
                " falls={:.0} kills={theirs:.0} cost={costs:.0} left={to_take:.0} called={} met={:.0} rate={rate:.2}",
                falls.iter().map(|x| x.1).sum::<f32>(), called.len(), count_on(&called)
            );
            stay(if ours_go { "the goal takes more" } else { "costs more than it saves" }, sums);'''),
("Result<HomeCall, Option<(&'static str, String)>> {\n        let mut foes","Result<HomeCall, Option<(f32, &'static str, String)>> {\n        let mut foes"),
("        Err(stays.map(|s| (s.1, s.2)))\n","        Err(stays)\n"),
("asked: Result<HomeCall, Option<(&'static str, String)>>) -> Option<HomeCall> {\n        let why = asked.as_ref().err().and_then(|e| e.as_ref()).map_or(\"\", |e| e.0);\n        let new = self.army.home_why.replace(why) != why;",
"asked: Result<HomeCall, Option<(f32, &'static str, String)>>) -> Option<HomeCall> {\n        let (foes, why) = asked.as_ref().err().and_then(|e| e.as_ref()).map_or((0.0, \"\"), |e| (e.0, e.1));\n        // (and again where the group grew: 17 foes in the base at 20:09 of v1a268 were the same reason as 2 a minute before, and told no more)\n        let old = self.army.home_why.get();\n        let new = old.1 != why || foes > old.0;\n        if new {\n            self.army.home_why.set((foes, why));\n        }"),
("if let Some((why, said)) = e.filter(|_| new)","if let Some((_, why, said)) = e.filter(|_| new)"),
("    pub home_why: std::cell::Cell<&'static str>,","    pub home_why: std::cell::Cell<(f32, &'static str)>,"),
("/// why nobody of the goal was called home at the last asking, told when it changes (","/// why nobody of the goal was called home at the last asking and of how many foes, told when it changes or they are more ("),
("        let call = self.home_calls(g, f, &all, to, raze_s, takes_m, |p, legs| them_in(&[(p, tick)], legs), || super::team::side_of_base(g)).ok();\n",
"        // (why nobody is called is told here too: unsaid, nothing showed why the 53 in our base at v1a268 20:03 drew nobody for 33 s)\n        let asked = self.home_calls(g, f, &all, to, raze_s, takes_m, |p, legs| them_in(&[(p, tick)], legs), || super::team::side_of_base(g));\n        let call = self.home_asked(f, g, asked);\n"),
]
for a,b in E: assert s.count(a)==1,(s.count(a),a[:80])
for a,b in E: s=s.replace(a,b)
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)

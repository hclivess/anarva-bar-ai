# a new builder is worth the work it helps with too, where a builder of ours can begin it
p='core-rs/src/brain/econ.rs'; s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
R=[("""        let mut jobs: Vec<(f32, f32, f32, Option<i32>, f32)> = Vec::new();
        let pooled""" if """        let mut jobs: Vec<(f32, f32, f32, Option<i32>, f32)> = Vec::new();
        let pooled""" in s else None, None)]
i=s.index("    fn constructor_value_now("); j=s.index("fn crew_takes(") if s.index("fn crew_takes(")>i else len(s)
body=s[i:]
a="            cv.options.contains(&def)\n"; assert body.count(a)==1
body=body.replace(a,"            helps.contains(&def)\n")
b="        for &opt in &cv.options {\n"; assert body.count(b)==2,body.count(b)
body=body.replace(b,"        for &opt in &helps {\n")
c="        let mut jobs: Vec<(f32, f32, f32, Option<i32>, f32)> = Vec::new();\n"; assert body.count(c)==1
k=body.index(c)
new='''        // what it works on: what it can begin itself, and what a builder of ours can begin, which it then helps with at its own power.
        // Credited with its own alone, a Butler (210 metal, power 140, three times an upgrade's work a minute per energy) read -0.9 to 2.7
        // where an Advanced Construction Bot (430, power 210) read 11 to 47: ours had 0-2 of them by 20:00 in eight practice games, Liduric 17
        // beside 5 advanced constructors (runs/replays_deep.db `ours-bar`). With nobody of ours able to begin it, a job is no work for it
        let kinds: std::collections::BTreeSet<i32> = self.world.own.values().filter(|o| o.done && !self.army.has(o.id)).map(|o| o.def).collect();
        let helps = helped(&cv.options, kinds.iter().filter_map(|&k| self.def(k)).filter(|d| d.builder && d.mobile).map(|d| &d.options[..]));
'''
# the insertion stands before the comment block that belongs to `jobs`
lines=body[:k].split('\n'); n=len(lines)-1
while lines[n-1].strip().startswith('//'): n-=1
body='\n'.join(lines[:n])+'\n'+new+'\n'.join(lines[n:])+body[k:]
s=s[:i]+body
m="/// The value of one constructor from this lab"; 
f="fn booked(plan: impl Iterator<Item = (f32, bool)>) -> f32 {"; assert s.count(f)==1
q=s.index(f); ls=s[:q].split('\n'); n=len(ls)-1
while ls[n-1].strip().startswith('///') or ls[n-1].strip().startswith('#['): n-=1
fn='''/// The buildings a new builder works on: its `own` options, then those a builder of ours (`ours`, one list a kind) can begin, each once
fn helped<'a>(own: &[i32], ours: impl Iterator<Item = &'a [i32]>) -> Vec<i32> {
    let mut all = own.to_vec();
    for &o in ours.flatten() {
        if !all.contains(&o) {
            all.push(o);
        }
    }
    all
}

#[cfg(test)]
mod helped_tests {
    use super::helped;

    /// A Butler (options 1, 2) beside an Advanced Construction Bot of ours (2, 9, the upgrade) helps with the upgrade; alone it
    /// has its own work only
    #[test]
    fn a_helper_works_on_what_one_of_ours_can_begin() {
        assert_eq!(helped(&[1, 2], [&[2, 9][..]].into_iter()), vec![1, 2, 9]);
        assert_eq!(helped(&[1, 2], [].into_iter()), vec![1, 2]);
    }
}

'''
s='\n'.join(ls[:n])+'\n'+fn+'\n'.join(ls[n:])+s[q:]
open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)

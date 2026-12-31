import glob
for p in glob.glob('core-rs/src/brain/*.rs'):
    t=open(p,encoding='utf8',newline='').read(); o=t
    t=t.replace("let mut best: Option<(f32, f32, f32, bool, f32)> = None;","let mut best: Option<(f32, f32, f32, Option<i32>, f32)> = None;")
    t=t.replace("let opts: Vec<(i32, bool)> = a.kinds.iter().map(|k| (k.opt, k.shared)).collect();","let opts: Vec<i32> = a.kinds.iter().map(|k| k.opt).collect();")
    t=t.replace("lab: Vec3, opts: &[(i32, bool)])","lab: Vec3, opts: &[i32])")
    t=t.replace("filter_map(|&(o, s)| self.spot_kind(g, &eco, &a, o, s, &ext))","filter_map(|&o| self.spot_kind(g, &eco, &a, o, &ext))")
    if t!=o: open(p,'w',encoding='utf8',newline='').write(t); print(p)

exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/army.rs',[
("""fn goals_cost(ids: &[i32], out: &[Party], t: f32, f: i32) -> f32 {
""","""/// A party alone is no larger attack: sent on to a farther goal 10 s after it set out, an Aggravator and two hurt Thugs died there for one Pawn
/// (v1a257 2:52 and 6:35). It ends its own goal first
fn goals_cost(ids: &[i32], out: &[Party], t: f32, f: i32) -> f32 {
    if out.iter().any(|p| ids.iter().all(|&u| p.has(u))) {
        return f32::INFINITY;
    }
"""),
("""        let cost = |ids: &[i32], f| super::goals_cost(ids, &army.out, 400.0, f).round();
        assert_eq!((cost(&[1, 2, 5, 9], 0), cost(&[5], 0), cost(&[9], 0)), (300.0, 300.0, 0.0));
        assert_eq!(cost(&[1], 11_880), 30_000.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1], 0), 400.0) > 0.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1], 11_880), 400.0) < 0.0);
""","""        let cost = |ids: &[i32], f| super::goals_cost(ids, &army.out, 400.0, f).round();
        assert_eq!((cost(&[1, 2, 5, 9], 0), cost(&[5, 9], 0), cost(&[9], 0)), (300.0, 300.0, 0.0));
        assert_eq!(cost(&[1, 9], 11_880), 30_000.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 9], 0), 400.0) > 0.0);
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 9], 11_880), 400.0) < 0.0);
        // v1a257: the same units with a farther goal are no larger attack
        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 2, 5], 0), 400.0) < 0.0);
"""),
])

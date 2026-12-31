exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
ed('core-rs/src/brain/army.rs',[
("""/// A party alone is no larger attack: sent on to a farther goal 10 s after it set out, an Aggravator and two hurt Thugs died there for one Pawn
/// (v1a257 2:52 and 6:35). It ends its own goal first
""","""/// One made up for the most part of a party already out is that party on its way to another goal, no larger attack: it ends its own first.
/// Stopped only where all of them were one party (v1a257 2:52, 6:35), one unit more let it pass: 145 parties were called off in v1a258, 120 of
/// the 143 matched by a new one with half or more of its units from the one party, 10 s (median) after that set out. T3's 80 became 82 and
/// turned after 1 s at 29:10; none of the 16 largest arrived, with 65,851 of army against 31,688
"""),
("    if out.iter().any(|p| ids.iter().all(|&u| p.has(u))) {","    if out.iter().any(|p| 2 * ids.iter().filter(|&&u| p.has(u)).count() > ids.len()) {"),
("assert_eq!((cost(&[1, 2, 5, 9], 0), cost(&[5, 9], 0), cost(&[9], 0)), (300.0, 300.0, 0.0));","assert_eq!((cost(&[1, 2, 5, 9, 10, 11, 12], 0), cost(&[5, 9], 0), cost(&[9], 0)), (300.0, 300.0, 0.0));"),
("        // v1a257: the same units with a farther goal are no larger attack\n        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 2, 5], 0), 400.0) < 0.0);\n",
"        // v1a257: the same units with a farther goal are no larger attack, nor are they with one more (v1a258 29:10, 80 and 2)\n        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 2, 5], 0), 400.0) < 0.0);\n        assert!(super::goal_pays(true, 9000.0, 1000.0, cost(&[1, 2, 3, 4, 5, 9], 0), 400.0) < 0.0);\n"),
])

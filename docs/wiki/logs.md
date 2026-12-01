# Log tags

[Back to the tree](index.md)

Every decision logs its inputs, so a blind input shows as `0` or `-` (CLAUDE.md, "Cover script blindness"). All lines go
to the engine's infolog through `g.log`. `f=` is the game frame (30 per second). File:line is the writer.

## Before the game

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-DEF]` | mod.rs:242 | `<name> hp= m= e= spd= los= armor= cat= w=` one per unit def | [init.md](init.md) |
| `[ANV-SPOT]` | mod.rs:278, 282 | a metal spot that does not take an extractor: `moved to (x,z) d= of reach`, or `none fits in reach` | [init.md](init.md) |
| `[ANV-SPOTS]` | mod.rs:331 | every spot | [init.md](init.md) |
| `[ANV-TIDE]` | mod.rs:316 | `<tidal> can stand at N points` | [init.md](init.md) |
| `[ANV-REACH]` | mod.rs:379 | move types with a path between the boxes | [init.md](init.md) |
| `[ANV-SLOPE]` | mod.rs:455 | `squares=WxH max= sloped= labs' least climb:` | [init.md](init.md) |
| `[ANV-INIT]` | mod.rs:463 | `core-rs <ver> defs= spots= map=WxH ourCom= theirCom= theirT1= ePerM= start= ourLabs=` | [init.md](init.md) |
| `[ANV-THEIRSTART]` | mod.rs:512, 513 | `likeliest: (x,z)=v ...` (top 8); `box centre (x,z) assumed start (x,z) v= cands=` | [start.md](start.md) |
| `[ANV-START]` | start.rs:40, 67, 74 | `box=... cands= H= best=(x,z) v= default=(x,z) v=`; `cand (x,z) v= <why>`; `path/straight from best:` | [start.md](start.md) |
| `[ANV-START] sent` | engine.rs:37 | `(x,z) r=` the start sent to the engine and its return | [start.md](start.md) |
| `[ANV-INIT] f= startMetal= startEnergy=` | mod.rs:558 | the starting store, read on the first frame | [init.md](init.md) |

## Builders and labs

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-PICK]` | econ.rs:3702 | `f= u= H= pM= pE= dem=m/e upkeep= mInc= mFull= spend= room= nosite= \| top 3 jobs with their notes` | [builders.md](builders.md) |
| `[ANV-ORDER] ... sim` | econ.rs:3616 | `u= sim h= <plan:got=[...]> -> <first> \| from <state>` | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... order` | econ.rs:3650 | `u= n= best= ratio_first= order a@x,z(v= b= w=) > ...` | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... first` | econ.rs:3667 | `u= what@x,z first: the others wait least after it` | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... build` | econ.rs:3718 | `u= build <name> at (x,y,z) ret=` the order sent | [builders.md](builders.md) |
| `[ANV-ORDER]` watch | mod.rs:616, 636, 646 | `arrived late: N frames`; `resent: N frames, the slowest order took D`; `never held: ...` | [orders.md](orders.md) |
| `[ANV-ORDER] ... idle` | mod.rs:1102 | `build <name> at (x,z) idle after N frames, builder at (x,z)` | [orders.md](orders.md) |
| `[ANV-DROP]` | econ.rs:3216 | `u= <name> at (x,z) after N frames, builder at (x,z) can_build=` | [orders.md](orders.md) |
| `[ANV-NANO]` | mod.rs:1075 | `#turret guards lab #lab d=` | [builders.md](builders.md) |
| `[ANV-FAC]` | econ.rs:4289 | `execute <name> <kind> v= face= pM= useM= over= room= raid= meet= lives= dead= held= en= <prior_note> \| top 4 ... scout=` | [labs.md](labs.md) |
| `[ANV] built` | mod.rs:1037 | `<name> t=<s>` each finished unit | |

## Economy and raid forecasts

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-SIM]` | mod.rs:925 | every 5 s: `<state> \| in30 m= e= wasteM= missE= \| now flows=m/e use=m/e pull=m/e` | [economy-sim.md](economy-sim.md) |
| `[ANV-RAID]` | mod.rs:956 | every 30 s: `ready= mid=x,z n/metal +0:... +30:... +60:... +120:...` | [raid-model.md](raid-model.md) |

## Fire, safety and the commander

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-SAFE] hold` | econ.rs:2992 | `<name> #id hold at (x,z) hp= dps_in= t_die= t_kill= taken= range= foes=` | [safety-retreat.md](safety-retreat.md) |
| `[ANV-SAFE] fight/leave` | econ.rs:3127 | `<name> #id fight\|leave at (x,z) to (x,z) hp= dps_in= t_die= t_kill= taken= foes= [name#id:dps ...]` | [safety-retreat.md](safety-retreat.md) |
| `[ANV-CLOAK]` | econ.rs:3098, 3141 | `on at (x,z) to (x,z) t_go= need_e= e= worth= cost=`; `#id off at (x,z)` | [safety-retreat.md](safety-retreat.md) |
| `[ANV-DGUN]` | mod.rs:1217 | `at <name>#id v= gain= ours= cost=` | [commander.md](commander.md) |

## Sight

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-HEARD]` | mod.rs:718 | `their commander #id not where last seen: at their start until seen` | [sight.md](sight.md) |
| `[ANV-HEARD] blip` | mod.rs:1277 | `blip #id at (x,z) read as <name> by its weapon` | [sight.md](sight.md) |
| `[ANV-HEARD] unseen weapon` | mod.rs:1310 | `unseen weapon W on #ours: carriers ...` | [sight.md](sight.md) |
| `[ANV-HEARD]` ghost | mod.rs:1397 | `<name> at (x,z) cells= from a hit at (x,z) reach=` | [sight.md](sight.md) |
| `[ANV-HEARD] gone` | mod.rs:1424 | a ghost removed | [sight.md](sight.md) |
| `[ANV-GONE]` | world.rs:153 | `#id def= at (x,z) no event`: an enemy that vanished from sight with no destroy event | [sight.md](sight.md) |

## Army and scouting

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-ARMY]` | army.rs:1985 | `<mode>[ kept] (x,z) n= spacing= ours= enemy= unseen= unknown_m= here= hit= <prior_note> meet= att= n_att= [why] second=` | [army.md](army.md) |
| `[ANV-POST]` | army.rs:1935 | `#raider at (x,z) n= of N save= loss= held= gs= t_kill=` | [army.md](army.md) |
| `[ANV-SKIP]` | army.rs:1949 | the same fields | [army.md](army.md) |
| `[ANV-HUNT]` | army.rs:1020 | `<name> #raider at (x,z) n= saved= loss= t= us= them= stayed=` | [army.md](army.md) |
| `[ANV-HUNT] end` | army.rs:803 | `#hunter on #raider <reason>` | [army.md](army.md) |
| `[ANV-SCOUT] send` | army.rs:1245 | `<name>#id to (x,z) t= cost= guessed= seen= looked=` | [scouting.md](scouting.md) |
| `[ANV-SCOUT] end` | army.rs:1107, 1085 | `#id at (x,z) d= los= seen=`; `#id dead at (x,z) on the way to (x,z) seen= trail=` | [scouting.md](scouting.md) |

## Self-assessment and timing

| Tag | Writer | Fields |
|---|---|---|
| `[ANV-CHECK]` | army.rs:2105 | every 60 s, read by `tools/check_game.py` and `tools/swing.py`: `t=Nm metal= energy= banked= army= enemyArmyKnown= ratio= moving= attack= raid= defend= none= killed= lost= idleBuilders= idleFactories= mInc= eInc= mex= ops= created= pulledBack= microContact= microFired= microNoReply=0 microOutranged=0 microIdleInRange=0 microStillHit=0` (the last four are written as 0, see [open-gaps.md](open-gaps.md)) |
| `[ANV-WALK]` | army.rs:2133 | after each check: `sum= n= id:job@dist s= age= ...` each builder's claim on our metal (rs105) |
| `[ANV-TIME]` | mod.rs:968, 979 | each minute: `ms per minute: world= safety= builders= factories= army= total= own= enemies=`; `jobs ms/calls: ...` per part of the job search |
| `[ANV-PANIC]` | lib.rs:53 | a Rust panic with its backtrace |

# Log tags

[Back to the tree](index.md)

Every decision logs its inputs, so a blind input shows as `0` or `-` (CLAUDE.md, "Cover script blindness"). All lines go
to the engine's infolog through `g.log`. `f=` is the game frame (30 per second). File:line is the writer.

```mermaid
flowchart LR
    DEC["A decision and its inputs"] --> LINE["ANV tag line in the infolog"]
    LINE --> CG["check_game.py and swing.py"]
    LINE --> OV["overview.py and the live page"]
    LINE --> SC["sim_check and decide offline"]
    TRUTH["Harness truth and deep capture"] --> CMP["Compare: a 0 or a huge number"]
    CG --> CMP
    OV --> CMP
    SC --> CMP
    CMP --> FIX["Fix the decision or expose the blind fact"]
    FIX --> DEC
    TIME["ANV-TIME frame cost"] --> FBUD["Frame budget"]
    click SC "#economy-sim"
    click FBUD "#frame-budget"
    click FIX "#open-gaps"
```

## Before the game

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-DEF]` | mod.rs:528 | `<name> hp= m= e= spd= los= armor= cat= w=`, one per unit def | [init.md](init.md) |
| `[ANV-SPOT]` | mod.rs:564, 477 | a metal spot that does not take an extractor: `moved to (x,z) d= of reach`, or `none fits in reach` | [init.md](init.md) |
| `[ANV-TIDE]` | mod.rs:613 | `<tidal> can stand at N points` | [init.md](init.md) |
| `[ANV-SPOTS]` | mod.rs:632 | every spot | [init.md](init.md) |
| `[ANV-REACH]` | mod.rs:685 | the move types with a path between the boxes | [init.md](init.md) |
| `[ANV-SLOPE]` | mod.rs:842 | `squares=WxH max= sloped= labs' least climb:` | [init.md](init.md) |
| `[ANV-INIT]` | mod.rs:850 | `core-rs <ver> defs= spots= map=WxH ourCom= theirCom= theirT1= ePerM= start= ourLabs=` | [init.md](init.md) |
| `[ANV-THEIRSTART]` | mod.rs:926, 784 | `likeliest: (x,z)=v ...` (top 8); `box centre (x,z) assumed start (x,z) v= cands=` | [start.md](start.md) |
| `[ANV-START]` | start.rs:58, 68, 73, 85 | `box=... cands= H= best=(x,z) v= default=(x,z) v=`; `cand (x,z) v= <why>`; `path/straight from best:`; `ms ...` the search's time | [start.md](start.md) |
| `[ANV-START] sent` | engine.rs:60 | `(x,z) r=`: the start sent to the engine, and its return | [start.md](start.md) |
| `[ANV-INIT] f= startMetal= startEnergy=` | mod.rs:1290 | the starting store, read on the first frame | [init.md](init.md) |

## Builders and labs

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-PICK]` | econ.rs:4564 | `f= u= H= pM= pE= dem=m/e upkeep= mInc= mFull= spend= room= nosite= \| top 3 jobs with their notes` | [builders.md](builders.md) |
| `[ANV-ORDER] ... sim` | econ.rs:4362 | `u= sim h= army_from= raid_at= <plan:got=[...]> -> <first> \| from <state>` | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... labsteps` | econ.rs | `u= labsteps after <first>: step:got/made= ...` (the lab at each step after the best other first) | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... order` | econ.rs:4397 | `u= n= best= ratio_first= order a@x,z(v= b= w=) > ... \| shadowed: <lab> v= t= under <kept> v= <note>` (labs whose site another job holds) | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... next as planned` | econ.rs:4441 | `u= what@x,z next as planned`: the plan's next job sent, not the search's lead | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... first` | econ.rs:4495 | `u= what@x,z first: the others wait least after it` | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... build` | econ.rs:4615 | `u= build <name> at (x,y,z) ret=`: the order sent | [builders.md](builders.md) |
| `[ANV-ORDER]` watch | mod.rs:1363, 1110, 1138, 1148 | `arrived late: N frames`; `taken back`; `resent: N frames, the slowest order took D`; `never held: N frames, resent, ...` | [orders.md](orders.md) |
| `[ANV-ORDER] ... idle` | mod.rs:2140 | `build <name> at (x,z) idle after N frames, builder at (x,z)` | [orders.md](orders.md) |
| `[ANV-DELAY]` | mod.rs:1338, 1081 | `u= <name> sent f= held after N frames (stands=)`; `late order sent f= held after N frames`: the measured order delay | [orders.md](orders.md) |
| `[ANV-DROP]` | econ.rs:3597 | `u= <name> at (x,z) after N frames, builder at (x,z) can_build=` | [orders.md](orders.md) |
| `[ANV-STUCK]` | econ.rs:3299 | `#u site (x,z) best= for N s: out of reach` | [builders.md](builders.md) |
| `[ANV-RECLAIM]` | econ.rs:4513 | `u= feature f at (x,z) v= t= rate= over ...` (`t_rez=`: seconds before their resurrector reaches the wreck; within the horizon the wreck is worth what it would raise) : a reclaim job taken | [builders.md](builders.md) |
| `[ANV-RECLAIM] more queued` | econ.rs | `u= N more queued, S s busy`: the wrecks queued after the first | [builders.md](builders.md) |
| `[ANV-ASSIST]` | econ.rs:5834 | `u= lab #id v= over the lead v= t=\|none [lab= bp= dm= free= eFree= t=]`: a builder put on a producing lab, worth more than its lead job | [builders.md](builders.md) |
| `[ANV-ASSIST] lab frame` | econ.rs:5864 | `u= lab frame #id t=: no job pays`: a builder with no paying job sent to the nearest unfinished lab of ours | [builders.md](builders.md) |
| `[ANV-FRAMES]` | army.rs:4292 | `n= name@x,z:built:owed:builders ...` once a minute: every unfinished building of ours, the metal it still owes and the builders on it | [builders.md](builders.md) |
| `[ANV-RESCUE]` | econ.rs:2145, 4317, 5376 | `to (x,z) <how> rate= <note>`; `done`; `none: <why>` | [builders.md](builders.md) |
| `[ANV-NANO]` | mod.rs:2614 | `#turret guards lab #lab d=` | [builders.md](builders.md) |
| `[ANV-NANO] builds lab frame` | mod.rs:2322, 2604 | `#turret builds lab frame #frame <name> d=, then lab #lab`; `#turret builds lab frame #frame, then the lab it guards`: a turret in reach of a new lab frame builds it first | [builders.md](builders.md) |
| `[ANV-FAC] execute` | econ.rs:5583 | `<name> <kind> v= face= pM= useM= over= room= raid= meet= lives= dead= held= en= <prior_note> \| top 4 ... scout=` | [labs.md](labs.md) |
| `[ANV-FAC] idle` | econ.rs:5555 | `<lab> #lid pM= m=cur+inc/s e=cur+inc/s build_e= \| <its picks>`: once when it stops, again when its best pick changes | [labs.md](labs.md) |
| `[ANV] built` | mod.rs:2070 | `<name> t=<s>`, each finished unit | |

## Economy and raid forecasts

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-SIM]` | mod.rs:1803 | every 5 s: `<state> \| in30 m= e= wasteM= missE= \| now flows=m/e use=m/e pull=m/e` | [economy-sim.md](economy-sim.md) |
| `[ANV-RPATH]` | est/raid.rs `raid_paths` | each look that walks: `pt= walks new= detour= moved= gone= (was pt= base x,z; now base x,z) kept= empty=`; `gone=` the walks from ground freed by a building of ours lost while a path was empty; `empty=` counts the shut paths (course kept, walked round the gap again only when a building gone opens the way). `detour empty from (x,z) to (x,z): from the trunk N steps`: a way round one of our buildings the engine found none for, walked instead from the trunk to the detour's end (one walk for every path through that gap) | [raid-model.md](raid-model.md) |
| `[ANV-PLAN] ... stale: their clock set by its own lab` | econ.rs `follow_plan` | the first plan, made before their clock existed (`Plan::blind`), weighed once more: `their first fighter at N s, weighed against the soonest M s` | [order-search.md](order-search.md) |
| `[ANV-PLAN] ... back to its frame` | econ.rs `follow_plan` | the builder came free with its job's frame still standing: `u= back to its frame: name@x,z` | [builders.md](builders.md) |
| `[ANV-RAID]` | mod.rs:1835 | every 30 s: `ready= mid=x,z their_home=x,z n/metal +0:... +30:... +60:... +120:...` | [raid-model.md](raid-model.md) |

## Fire, safety and the commander

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-SAFE] hold` | econ.rs:2510 | `<name> #id hold at (x,z) hp= dps_in= t_die= t_kill= taken= range= foes= near= reach= fleeing= coming= outpaces= on_ours=` | [safety-retreat.md](safety-retreat.md) |
| `[ANV-SAFE] fight/leave` | econ.rs:2811 | `<name> #id fight\|leave at (x,z) to (x,z) hp= dps_in= t_die= t_kill= taken= fin= e_free= dps= foes= [name#id:dps ...] line=[...] <cover>` | [safety-retreat.md](safety-retreat.md) |
| `[ANV-SAFE] fight over` | econ.rs:2087 | the fight ended | [safety-retreat.md](safety-retreat.md) |
| `[ANV-CLOAK]` | econ.rs:2771, 5003 | `on at (x,z) to (x,z) t_go= need_e= e= worth= cost=`; `#id off at (x,z)` | [safety-retreat.md](safety-retreat.md) |
| `[ANV-DGUN]` | mod.rs:2324 | `at <name>#id v= gain= ours= cost=` | [commander.md](commander.md) |

## Sight and measured facts

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-HEARD]` | mod.rs:1569 | `their commander #id not where last seen: at their start until seen` | [sight.md](sight.md) |
| `[ANV-HEARD] blip` | mod.rs:2534, 2333 | `blip #id at (x,z) read as <name>`, by its weapon or by its speed | [sight.md](sight.md) |
| `[ANV-HEARD] unseen weapon` | mod.rs:2856 | `unseen weapon W on #ours: carriers ...` (`none: a death blast` when no unit fires it) | [sight.md](sight.md) |
| `[ANV-HEARD]` ghost | mod.rs:2941 | `<name> at (x,z) cells= from a hit at (x,z) reach=` | [sight.md](sight.md) |
| `[ANV-HEARD] gone` | mod.rs:2968 | a ghost removed | [sight.md](sight.md) |
| `[ANV-HEARD] tower` | mod.rs:2811 | `tower #id <name> at (x,z) hit #ours at (x,z), D away (range R) los= radar=`: a tower's reach grown past its range (`hit_reach`) | [sight.md](sight.md) |
| `[ANV-GONE]` | world.rs:249 | `#id def= at (x,z) no event`: an enemy that vanished from sight with no destroy event | [sight.md](sight.md) |
| `[ANV-CAPTURED]` | engine.rs:220, world.rs:237 | `#id to team`; `#id def= at now team`: a unit that changed team | [sight.md](sight.md) |
| `[ANV-CAPTURE]` | mod.rs:2401 | `#id at (x,z) taken=p (+d) by #by`: capture progress on one of ours, counted as damage | [sight.md](sight.md) |
| `[ANV-LAND]` | mod.rs:2445 | `<weapon> on <armour> shots= share=`: the share of a weapon's damage that lands, logged at each doubling of shots | [valuation.md](valuation.md) |
| `[ANV-WRECK]` | mod.rs:1277 | `def= share= after=`: a wreck's metal over its unit's cost, when it raises `wreck_share` | [valuation.md](valuation.md) |

## Unit micro

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-STEP]` | mod.rs:2716 | `u= <name> at (x,z) #eid dist= dy= reach= -> (x,z)`: a unit walked into reach of a foe it can't hit from where it holds | [army.md](army.md) |
| `[ANV-AIM]` | mod.rs (`micro`) | `u= <name> #eid <name> threat= rate= left= worth= value= of= was=`: a unit's target, chosen by worth, sent when it changes; `threat` in value a second (guns, and a resurrector's raising) | [army.md](army.md) |
| `[ANV-NOREACH]` | mod.rs:2615 | `u= <name> at (x,z) #eid: no shot from its step` | [army.md](army.md) |

## Army and scouting

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-ARMY]` | army.rs:3876 | `<mode>[ kept] (x,z) n= spacing= ours= enemy= unseen= unknown_m= here= hit= <prior_note> meet= att= n_att= gs_min=v@x,z(g= way= more= t_fight= t=) [why] second=` (the least guarded target's parts: guard, the way's, more coming, fight time, travel); an attack's `why` ends `mob=` (their army's hp in the guard, the only part `killed` counts) and `base_t=dps/hp` (their unseen buildings as towers, at their unseen commander's start) | [army.md](army.md) |
| `[ANV-FORM]` | army.rs:4171 | `<mode> n= sent= why=newA/tgtB/formC/goD waiting= slowest=Ns <who> wave=a/b wave_t=Ns off_ground= rows= spread= behind=[ out_of_reach=]`: the formation's orders this tick, each by its cause: a member with no place yet, the target moved, its place in the line moved, released from holding; `slowest` = when the fight can start (holders wait for it), `wave_t` = the wave's last arrival, `out_of_reach` = holders stepped out of their towers' reach (shown only when above 0) | [army.md](army.md) |
| `[ANV-POST]` | army.rs:3714 | `<note> at (x,z) n= of N save= loss= held= gs= t_kill= stand=`: a post sent | [army.md](army.md) |
| `[ANV-POST] ended` | army.rs:2413, 2287, 2304, 2314 | the raider gone, unseen, home, or the guarded unit gone | [army.md](army.md) |
| `[ANV-POST] dropped/kept` | army.rs:2534, 2368 | `a= gs= t_raider= t_back=`; `a= gs= t_fight= t_raider= t_back= on= freed=` (members past the fewest that win sent back to the body) | [army.md](army.md) |
| `[ANV-POST] dropped ... not worth it` | army.rs | `save= loss= held= a= gs=`: a kept post whose save no longer pays for its loss and the members' time | [army.md](army.md) |
| `[ANV-SKIP]` | army.rs:3728 | the post's fields with `react=` and `stand=`: a post not sent | [army.md](army.md) |
| `[ANV-HUNT]` | army.rs:1375 | `<name> #raider at (x,z) n= saved= loss= t= us= them= stayed=` | [army.md](army.md) |
| `[ANV-HUNT] end` | army.rs:1124 | `#hunter on #raider <reason>` | [army.md](army.md) |
| `[ANV-RAIDP] sent` | army.rs:1834 | `n= of <free> to (x,z) v= <note>`: a raiding party sent at an extractor of theirs we know, its walk round their towers | [army.md](army.md) |
| `[ANV-RAIDP] end` | army.rs:1636, 1652 | `n= at (x,z) spot (x,z): beaten where it stands\|the extractor is gone`; `the party is dead` | [army.md](army.md) |
| `[ANV-RAIDP] none` | army.rs:1852 | `free= towers= buildings= extractors= on spots= lost at= worth under loss=`: why no party went | [army.md](army.md) |
| `[ANV-RAIDP] killed` | mod.rs:3790 | `#id <name> at (x,z): the nearest member d off`: a building of theirs killed while a party was out | [army.md](army.md) |
| `[ANV-WEDGED]` | army.rs:1517, 1852 | `#u <name> at (x,z) moved d of D (speed x delay) from (x,z), N short of (x,z)`; `#u free` | [army.md](army.md) |
| `[ANV-SCOUT] send` | army.rs:1707 | `<name>#id to (x,z) t= cost= guessed= seen= looked=` | [scouting.md](scouting.md) |
| `[ANV-SCOUT] end` | army.rs:1540, 1405 | `#id at (x,z) d= los= seen= labs=[...]`; `#id dead at (x,z) on the way to (x,z) seen= trail=` | [scouting.md](scouting.md) |
| `[ANV-FOES]` | army.rs:4004 | each minute: `n= [name#id@x,z:seen L R ...]`, every enemy fighter we keep, with its last sighting and whether it is in sight (L) or on radar (R) | [army.md](army.md) |

The army's `[ANV-FORM]`, `[ANV-POST]` and `[ANV-SKIP]` lines are collected during a run and written when it ends.

## Self-assessment and timing

| Tag | Writer | Fields |
|---|---|---|
| `[ANV-CHECK]` | army.rs:4039 | every 60 s, read by `tools/check_game.py` and `tools/swing.py`: `t=Nm metal= energy= banked= army= enemyArmyKnown= ratio= moving= attack= raid= defend= none= killed= lost= idleBuilders= idleFactories= mInc= eInc= mex= ops= created= pulledBack= microContact= microFired= microNoReply= microOutranged= microIdleInRange= microStillHit= microShort= microStepped= microAimed=`. The `micro*` fields are unit-seconds this minute, counted in the micro pass (mod.rs:2725-2743); `microStepped` is the steps ordered, `microAimed` the targets given (`[ANV-AIM]`) |
| `[ANV-WALK]` | army.rs:4075 | after each check: `sum= n= id:job@dist s= age= ...`, each builder's claim on our metal (rs105) |
| `[ANV-TIME]` | mod.rs:1851, 1573 | each minute: `world= safety= builders= factories= army= total= own= enemies= worst= over= worst_at= worst_parts=a/b/c/d/e worst_jobs=`; then `jobs ms/calls: <part>=ms/n ... <kind>@<who>=ms/n`. `worst` is the slowest frame, `over` the frames over 1000/30 ms; see [frame-budget.md](frame-budget.md) |
| `[ANV-PANIC]` | lib.rs:58 | a Rust panic with its backtrace |

`[ANV-IDLE]` is no longer written; the micro counts in `[ANV-CHECK]` took its place.

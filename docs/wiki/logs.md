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
| `[ANV-TIDE]` | mod.rs:841 | `<tidal> can stand at N points` | [init.md](init.md) |
| `[ANV-SPOTS]` | mod.rs:860 | every spot | [init.md](init.md) |
| `[ANV-UPS]` | jobs/mex.rs | a pick with extractors of our side to raise: how many stand, have no way, were weighed, pay; open spots that pay | [builders.md](builders.md) |
| `[ANV-REACH]` | mod.rs:919 | the move types with a path between the boxes | [init.md](init.md) |
| `[ANV-SLOPE]` | mod.rs:1132 | `squares=WxH max= sloped= labs' least climb:` | [init.md](init.md) |
| `[ANV-INIT]` | mod.rs:1140 | `core-rs <ver> defs= spots= map=WxH ourCom= theirCom= theirT1= ePerM= start= ourLabs=` | [init.md](init.md) |
| `[ANV-THEIRSTART]` | mod.rs:1216, 784 | `likeliest: (x,z)=v ...` (top 8); `box centre (x,z) assumed start (x,z) v= cands=` | [start.md](start.md) |
| `[ANV-START]` | start.rs:58, 68, 73, 85 | `box=... cands= H= best=(x,z) v= default=(x,z) v=`; `cand (x,z) v= <why>`; `path/straight from best:`; `ms ...` the search's time; `fields to N spots for M builder move types: F, to the commander's stands: S, in T ms` (the walk fields made before frame 0: every spot's middle, and where the commander stands to build each extractor from the chosen start) | [start.md](start.md) |
| `[ANV-START] sent` | engine.rs:64 | `(x,z) r=`: the start sent to the engine, and its return | [start.md](start.md) |
| `[ANV-INIT] f= startMetal= startEnergy=` | mod.rs:1684 | the starting store, read on the first frame | [init.md](init.md) |

## Builders and labs

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-PICK]` | econ.rs:6539 | `f= u= H= pM= pE= dem=m/e upkeep= mInc= mFull= spend= room= nosite= \| top 3 jobs with their notes` (an extractor's note: `up=0` a free spot, `1` over our own basic one, `2` over an ally's; a generator's: `short=` the energy a second the forecast lacks, `due=` the seconds from now by which it has to stand) | [builders.md](builders.md) |
| `[ANV-ORDER] ... sim` | econ.rs:4745 | `u= sim h= army_from= raid_at= com=<the metal the commander's cover keeps>[ours dps= hp= \| the raider dps= hp= m=] turn_at=<the second the army turns the first raid> asked=<plans run>/<jobs open> <plan:got=[e+<energy buildings added> <lab> lab<its place> b<its builders> ...]> -> <first> \| from <state>` | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... labsteps` | econ.rs | `u= labsteps after <first>: step:got/made= ...` (the lab at each step after the best other first) | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... order` | econ.rs:4777 | `u= n= best= ratio_first= order a@x,z(v= b= w=) > ... \| shadowed: <lab> v= t= under <kept> v= <note>` (labs whose site another job holds) | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... next as planned` | econ.rs:6374 | `u= what@x,z next as planned`: the plan's next job sent, not the search's lead | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... first` | econ.rs:6447 | `u= what@x,z first: the others wait least after it` | [order-search.md](order-search.md) |
| `[ANV-ORDER] ... build` | econ.rs:6587 | `u= build <name> at (x,y,z) ret=`: the order sent | [builders.md](builders.md) |
| `[ANV-ORDER]` watch | mod.rs:1684, 1110, 1138, 1148 | `arrived late: N frames`; `taken back`; `resent: N frames, the slowest order took D`; `never held: N frames, resent, ...` | [orders.md](orders.md) |
| `[ANV-ORDER] ... idle` | mod.rs:3024 | `build <name> at (x,z) idle after N frames, builder at (x,z)` | [orders.md](orders.md) |
| `[ANV-DELAY]` | mod.rs:1759, 1081 | `u= <name> sent f= held after N frames (stands=)`; `late order sent f= held after N frames`: the measured order delay | [orders.md](orders.md) |
| `[ANV-DROP]` | econ.rs:4909 | `u= <name> at (x,z) after N frames, builder at (x,z) can_build=` | [orders.md](orders.md) |
| `[ANV-CAUGHT]` | econ.rs `builders` | `#u site (x,z) best= left= at (x,z) course= ends= off`: a late builder our ground has a way for, led there by its points (`led_by`); `course` the points the engine's way had, `ends` how far from the site it ended | [builders.md](builders.md) |
| `[ANV-STUCK]` | econ.rs:4570 | `#u site (x,z) best= for N s: out of reach at (x,z) near= reach= frame=`: the builder's place as the world has it, its straight distance to the site, its reach and whether a frame of its job stands there (a walker past its time the world had not read since is read first). ` wedged` at the end: the site has a way, the builder does not get on where it stands, and the site is barred from there alone (`NoWay::from`); without it, barred to the move type from anywhere | [builders.md](builders.md) |
| `[ANV-DOOR]` | mod.rs (a building of ours finished) | `u= <name> at (x,z) stands in a lab's door` or `is a lab with its door built on`, `builder=`: our and our allies' labs count, a plant whose units all fly does not. Read by the stop gate `door` |
| `[ANV-PEN]` | econ.rs `builders` (`pen_of`, `shut_in` in site.rs) | `#u shut in on N squares site= doors= takes #id`: the late builder is the one shut in, not its site: the squares (8 elmos) it can stand on, how many buildings alone let it out, and the one of ours it takes away (`none`: a lab, an ally's, or dearer than the builder). Its site is not barred to the others | [builders.md](builders.md) |
| `[ANV-RECLAIM]` | econ.rs:4905 | `u= feature f at (x,z) v= t= rate= over ...` (`t_rez=`: seconds before their resurrector reaches the wreck; within the horizon the wreck is worth what it would raise) (`risk=`: the builder's death priced; `dies=` its chance, and its parts `at=` the wreck, `way=` on the walk, `fire=` under their towers, `unseen=` to foes nobody saw; the yield is counted for the chance it lives, and for what it brought in before; closed by `tools/reclaim_close.py`) : a reclaim job taken | [builders.md](builders.md) |
| `[ANV-REPAIR]` | econ.rs `repair_pick` | `u= <builder> repairs #id <def> worth= in S s + walk W s dies= rate= hurt=`: a builder whose search found nothing that pays repairs the hurt unit of ours giving back the most worth a second (`worth` = value x missing health share; `in` the engine's repair time, build power / build time; `hurt=` our units hit and not yet whole). Since 2026-12-26 our fighters too: mended where they stand, never followed, the seconds and the worth only those they stay in reach for (`mend_there`), a constructor's own risk charged (`mend_risk`, its chance to die `dies=`), since 2026-12-27 at buildings too | [builders.md](builders.md) |
| `[ANV-ASSIST]` | econ.rs:6636 | `u= lab #id v= over the lead v= t=\|none [lab= bp= dm= free= eFree= t=]`: a builder put on a producing lab, worth more than its lead job. `[frame=<lab>#id at= worth= bp=<its own>+<those on it> t=<walk>+<build> saved= off= short=]` in place of `[lab=...]`: on the frame of our first lab of a tier above, done `saved` seconds sooner | [builders.md](builders.md) |
| `[ANV-ASSIST] lab frame` | econ.rs:6676 | `u= lab frame #id t=: no job pays`: a builder with no paying job sent to the nearest unfinished lab of ours | [builders.md](builders.md) |
| `[ANV-FRAMES]` | army.rs:5657 | `n= name@x,z:built:owed:builders ...` once a minute: every unfinished building of ours, the metal it still owes and the builders on it | [builders.md](builders.md) |
| `[ANV-RESCUE]` | econ.rs:3246, 4317, 5376 | `to (x,z) <how> rate= <note>` (the note's `walk=`: the commander's route and site priced by `com_risk`); `done`; `none: <why>` | [builders.md](builders.md) |
| `[ANV-NANO]` | mod.rs:3006 | `#turret guards lab #lab d=` | [builders.md](builders.md) |
| `[ANV-NANO] builds lab frame` | mod.rs:2709, 2604 | `#turret builds lab frame #frame <name> d=, then lab #lab`; `#turret builds lab frame #frame, then the lab it guards`: a turret in reach of a new lab frame builds it first | [builders.md](builders.md) |
| `[ANV-FAC] execute` | econ.rs:8013 | `<name> <kind> v= face= pM= useM= over= room= raid= meet= lives= dead= held= en= <prior_note> \| top 4 ... scout= ... allyN:<value a second>(pays=m/e)` (each ally's order of this lab beside `pace=`) | [labs.md](labs.md) |
| `[ANV-FAC] idle` | econ.rs:7986 | `<lab> #lid pM= m=cur+inc/s e=cur+inc/s build_e= \| <its picks>`: once when it stops, again when its best pick changes | [labs.md](labs.md) |
| `[ANV] built` | mod.rs:2914 | `<name> t=<s>`, each finished unit | |
| `[ANV] lost` | mod.rs (`on_destroyed`) | `<name> t=<s> by=<killer> at=(x,z) f= u= kid=<killer id> since=<frame first known, -1 never>`, each finished unit of ours killed (`lost frame`: unfinished); a plane that crashed names whoever hit it last (`killer_of`) | `fight_close.py`, `stop_gates.py` |
| `[ANV] killed` | mod.rs (`on_enemy_destroyed`) | `<name> t=<s> at=(x,z) f= u=<id>`, each unit of theirs killed | `fight_close.py`, `help_close.py` |
| `[ANV-STANCE]` | army.rs | `f= squad=#k n= at=(x,z) hunt\|post\|intercept to=(x,z) #target rate= gain= walk=s fight=s ours= theirs= lost= killed= saved=`: the fight a party sets out on with its forecast (`strike` in games before 2026-12-28) | `fight_close.py`, `misjudged`, `overrated`, `live.py`, `stances.py` |
| `[ANV-SENT]` | army.rs (beside `[ANV-STANCE]`) | `f= squad=#k members=a,b,..`: who went on it, so its forecast is closed with what they lost | `fight_close.py`, `misjudged`, `unclosed` |

## Economy and raid forecasts

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-SEAT]` | engine.rs (`event`) | once a game minute, each AI: `waited=` ms the engine's thread stood with it, `most=` ms of the longest one, `behind=` most frames an order came late, `asks=` questions and orders, `late=` those asked while it decided, `lost=` wakings lost between the two threads (0, or it is a fault), `held=` ms it stood waiting for the engine's thread (over 1 ms each), `longest=` of them, `waits=` how many, `spells=` its stretches of deciding under 1/2/4/8/16/33/100 ms and longer | seat.rs |
| `[ANV-SIM]` | mod.rs:1681 | every 5 s: `<state> \| in30 m= e= wasteM= missE= \| now flows=m/e use=m/e pull=m/e \| wind now= ahead= h= turbines=yes\|blocked` (in `<state>`, a 14th field of a flow is the energy a second a converter to be will convert; a `-` after a flow's rank: its builder is on low build priority; `blocked`: the game bars wind turbines on this map, Comet Catcher; the wind is weather, no energy of ours) | [economy-sim.md](economy-sim.md) |
| `[ANV-EUSE]` | mod.rs | every 5 s: `f= use= com= con= nano= lab= raise= upkeep= conv= rest=`: the energy in use a second by origin. `use` is the engine's measured use; the commander, constructors, turrets (`nano`), labs and resurrection are the model's flows by who draws them (`sim::Flow::who`), `upkeep` the units' standing upkeep, `conv` the converters' draw (`mmUse`), `rest` what was measured and no origin covers (shots, cloak; negative: the model counts more than was drawn). The live page's *Energy draw by origin* | [economy-sim.md](economy-sim.md) |
| `[ANV-STALL]` | mod.rs | when our energy begins to stall (`f= energy begins e=cur/store inc= pull= paid=`: the engine paid less than was pulled, read at the team update) and when it ends (`f= energy ends secs=`). The stop gate `stall` (tools/stop_gates.py) | [README](../../README.md) |
| `[ANV-ASKING]` | mod.rs | every game minute: `f= frames= early= questions= by=question@part:n,...`: frames questions were asked in, those within 30 frames of another (`cause::ASK_FRAMES`), and who asked in them (the gate `asking`). The part is the timed part it asked in; outside every timed part it is the line that asked (`brain/army.rs#4109`, `cause::asker`), which the page shows with its function. `@-` (nobody named, logs before v1a165) fails the gate |
| `[ANV-RATE]` | mod.rs | every game minute: `f= q= q_ms= ev= orders= by=kind:n,...`: orders given to units that minute (the decision gate's `rate`: never more than `ev=`, warned under 50 events an order), engine questions asked that minute and their engine time (in memory a question the world model answers counts, at no time), events received (`ev=` without the updates) and each kind's count. The live page's *Queries a minute* and *Events a minute* | [engine-questions.md](engine-questions.md) |
| `[ANV-RPATH]` | est/raid.rs `raid_paths` | each look that walks: `pt= walks new= detour= moved= gone= (was pt= base x,z; now base x,z) kept= empty=`; `gone=` the walks from ground freed by a building of ours lost while a path was empty; `empty=` counts the shut paths (course kept, walked round the gap again only when a building gone opens the way). `detour empty from (x,z) to (x,z): from the trunk N steps`: a way round one of our buildings the engine found none for, walked instead from the trunk to the detour's end (one walk for every path through that gap). `step i (x,z) blocked: no path from it to (x,z)`: a trunk step the engine walks nowhere from, marked, the path taken whole from the trunk's start. `no way to (x,z): none from step i nor from the trunk's start`: the building has no way to it; no step marked, two questions | [raid-model.md](raid-model.md) |
| `[ANV-PLAN] ... stale: an ally builds a lab of the tier above since it was priced` | econ.rs `follow_plan` | a held plan with an advanced lab, made before an ally told of its own (`ally_lab_new`), weighed again; only for a team with a finished lab (`ally_outdoes`) |
| `[ANV-PLAN] ... stale: their clock set by its own lab` | econ.rs `follow_plan` | the first plan, made before their clock existed (`Plan::blind`), weighed once more: `their first fighter at N s, weighed against the soonest M s` | [order-search.md](order-search.md) |
| `[ANV-PLAN] ... stale: metal binds where energy did when it was priced` | econ.rs `follow_plan` | a plan priced while energy alone bound (`Plan::e_binds`, not `Plan::m_binds`), weighed again once energy is at its floor and metal binds: `(pM=x, pE=y)`. v1a12: three Solars held in a metal stall 1:50-3:51 before it | [order-search.md](order-search.md) |
| `[ANV-PLAN] ... back to its frame` | econ.rs `follow_plan` | the builder came free with its job's frame still standing: `u= back to its frame: name@x,z` | [builders.md](builders.md) |
| `[ANV-RAID]` | mod.rs:2418 | every 30 s: `ready= mid=x,z their_home=x,z n/metal +0:... +30:... +60:... +120:...` | [raid-model.md](raid-model.md) |

## Fire, safety and the commander

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-ESCORT]` | escort.rs | `go #b to= stand= danger= stake= net= left= walk= free= soon= n= near= who=[]`: `n` fighters sent ahead of constructor `b`, to `stand` on the foe's way to its job. `none #b ...`: weighed, nobody sent (`free=0` nobody free, `soon=0` none gets there first, else not worth it). `on #u with=#b to=`: fighter `u` is taken on ahead of its constructor (only orders really sent; up to v1a143 also those dropped as the same place, 1,260 lines for 254-395 orders). `end #b from= died= sent= fell=`: the trip is over, the constructor died or not, how many of the escort fell |
| `[ANV-LINE]` | line.rs | the team's front line, when what it is worked out from changed: `cover=` how far to its side a fighter stops a foe, `groups=` squares with buildings of the team, `ways=` the enemy's walks to them, `round=` how many of those go round the stretches on the shortest ones, then each stretch `x,z:w=worth/n=ways`. An army weighing one shows it in `[held x,z:w=(line=)/.../m=foes met there/k=what we could kill/t=foes it is ready for/a=allies]` |
| `[ANV-WAY]` | team.rs (`walk_over`) | `f= u= from= secs= walked= told= died=`: a builder's walk to a job is over, by its next job or its death: the walk's seconds, those walked, the chance told that it dies on the way from foes nobody saw, by the ground it crosses (`WayDeaths`), and whether it did | [tools.md](tools.md) (`way_close.py`) |
| `[ANV-SAFE] hold` | econ.rs:3654 | `<name> #id hold at (x,z) hp= dps_in= t_die= t_kill= taken= range= foes= near= reach= fleeing= coming= outpaces= on_ours=` | [safety-retreat.md](safety-retreat.md) |
| `[ANV-SAFE] stay … refused=` | econ.rs `leaves` | why the walk was not taken: `dies` (its fire at least its health), `shot` (a gun reaches the end; builders only), `open` (no cover; builders only) |
| `[ANV-SAFE] fight/leave` | econ.rs:4044 | `<name> #id fight\|leave at (x,z) to (x,z) hp= dps_in= t_die= t_kill= taken= fin= e_free= dps= foes= [name#id:dps ...] line=[...] <cover>` (`to_cover=1` a walk to cover, `step_out=1` the commander's few steps out of the reach of guns it can't answer), and `unsent` where the unit's last order still stands its 10 s and this walk was refused (it is then no walk out), `finish=#id` where a stand it would lose goes for their only commander instead, dead by our weapons before ours is | [safety-retreat.md](safety-retreat.md) |
| `[ANV-SAFE] stay` | econ.rs (`safety`) | the commander: `<name> #id stay at (x,z) dps_in= t_die= fire_at= t_kill= hp= wins= taken= run= line=[#id:dps/seconds till it is dead@seconds till it fires] kited= chased= pays= foes= <cover>`; a builder: `<name> #id stay at (x,z) dps_in= t_die= fire_at= foes= fire= hp= t_go= work= worth= job= <cover>`: a builder (never the commander) with work where it stands (`job=` build, assist or reclaim; one with none leaves) kept at its job, its walk to the best cover longer than its time to die or costing more work there and back than it is worth | [safety-retreat.md](safety-retreat.md) |
| `[ANV-FAC] takes=a/b` | econ.rs (`Army::raid_expects`) | converted worth: what the forecast raid takes of ours over the horizon with the army as it stands, and all it could take | [labs.md](labs.md) |
| `[ANV-SAFE] walk stopped` | econ.rs (`safety`, `stay_ends_walk`) | `<name> #id walk stopped kept=`: a stay stopped the walk safety had sent the unit on; `kept=0`: that walk had no record left | [safety-retreat.md](safety-retreat.md) |
| `[ANV-SAFE] fight over` | econ.rs:3182 | the fight ended | [safety-retreat.md](safety-retreat.md) |
| `[ANV-CLOAK]` | econ.rs:3981, 5003 | `on at (x,z) to (x,z) t_go= need_e= e= worth= cost=`; `#id off at (x,z) near=<name@dist/reach came=>\|- e=`: why it came off, the nearest of theirs that can have it in range before it reaches cover (`-`: none), the chance and the energy store | [safety-retreat.md](safety-retreat.md) |
| `[ANV-DGUN]` | mod.rs (`dgun`) | `at <name>#id v= gain= ours= cost= saves=`; `off #id from=(x,z)`: an order not yet fired taken back; `over #id`: its fight is over, the Commander is the economy's again | [commander.md](commander.md) |

## Sight and measured facts

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-HEARD]` | mod.rs:2081 | `their commander #id not where last seen: at their start until seen` | [sight.md](sight.md) |
| `[ANV-HEARD] blip` | mod.rs:3574, 2333 | `blip #id at (x,z) read as <name>`, by its weapon or by its speed (a motion no larger than a radar dot's own drift, 15.9 a second, is none: `world.rs` `true_motion`) | [sight.md](sight.md) |
| `[ANV-HEARD] unseen weapon` | mod.rs:4202 | `unseen weapon W on #ours: carriers ...` (`none: a death blast` when no unit fires it) | [sight.md](sight.md) |
| `[ANV-HEARD]` ghost | mod.rs:4291 | `<name> at (x,z) cells= from a hit at (x,z) reach=` | [sight.md](sight.md) |
| `[ANV-HEARD] gone` | mod.rs:4319 | a ghost removed | [sight.md](sight.md) |
| `[ANV-HEARD] tower` | mod.rs:3546 | `tower #id <name> at (x,z) hit #ours at (x,z), D away (range R) los= radar=`: a tower's reach grown past its range (`hit_reach`) | [sight.md](sight.md) |
| `[ANV-GONE]` | world.rs:443 | `#id def= at (x,z) no event`: an enemy that vanished from sight with no destroy event | [sight.md](sight.md) |
| `[ANV-CAPTURED]` | engine.rs:305, world.rs:431 | `#id to team`; `#id def= at now team`: a unit that changed team | [sight.md](sight.md) |
| `[ANV-CAPTURE]` | mod.rs:3388 | `#id at (x,z) taken=p (+d) by #by`: capture progress on one of ours, counted as damage | [sight.md](sight.md) |
| `[ANV-LAND]` | mod.rs:3432 | `<weapon> on <armour> shots= share=`: the share of a weapon's damage that lands, logged at each doubling of shots | [valuation.md](valuation.md) |

## Unit micro

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-STEP]` | mod.rs:4049 | `u= <name> at (x,z) #eid dist= dy= reach= -> (x,z)`: a unit walked into reach of a foe it can't hit from where it holds | [army.md](army.md) |
| `[ANV-FIRE]` | mod.rs | `f= u=` a unit of ours holds its fire (a foe in its reach stands where the blast costs us more than it, `defs::blast_costs`) or fires at will again (`fire_held`); on a change only |
| `[ANV-AIM]` | mod.rs (`micro`) | `u= <name> #eid <name> threat= rate= left= worth= value= of= was=`: a unit's target, chosen by worth, sent when it changes; `threat` in value a second (guns, and a resurrector's raising) | [army.md](army.md) |
| `[ANV-NOREACH]` | mod.rs:3787 | `u= <name> at (x,z) #eid: no shot from its step` | [army.md](army.md) |

## Army and scouting

| Tag | Writer | Fields | Page |
|---|---|---|---|
| `[ANV-ARMY]` | army.rs:4558 | `<mode>[ kept] (x,z) n= spacing= ours= enemy= unseen= unknown_m= here= hit= <prior_note> meet= [why] second=` | [army.md](army.md) |
| `[ANV-FORM]` | army.rs:4666 | `<mode> n= sent= why=newA/tgtB/formC/goD waiting= slowest=Ns <who> wave=a/b wave_t=Ns off_ground= rows= spread= behind=[ out_of_reach=]`: the formation's orders this tick, each by its cause: a member with no place yet, the target moved, its place in the line moved, released from holding; `slowest` = when the fight can start (holders wait for it), `wave_t` = the last arrival of ours in the wave, `foes` = the enemies counted at the target by `slowest`, the same ones the choice of front counts, `allies` = the allies' fighters bound for the same fight that were counted (0 where ours win alone), `out_of_reach` = holders stepped out of their towers' reach (shown only when above 0) | [army.md](army.md) |
| `[ANV-POST]` | army.rs:5139 | `<note> at (x,z) n= of N save= loss= held= gs= t_kill= stand=`: a post sent (`gs` holds the raider at `post_need` of itself) | [army.md](army.md) |
| `[ANV-HITB]` | mod.rs (`on_damaged`, `on_enemy_destroyed`) | `<raider> #id hit <ours> at (x,z): raiders that hit ours= killed= live=`; `#id killed: ...`: the book the tower's `q` reads | [towers.md](towers.md) |
| `[ANV-PAIR]` | econ.rs (`pair_job`) | `<tower>@x,z after mex@x,z v= t=`, or `no site for <tower> by mex@x,z`: the extractor's tower ordered as the builder's next job | [builders.md](builders.md) |
| `[ANV-POST] ended` | army.rs:3509, 2287, 2304, 2314 | the raider gone, unseen, home, or the guarded unit gone | [army.md](army.md) |
| `[ANV-POST] dropped/kept` | army.rs:3025, 2368 | `a= gs= t_raider= t_back=`; `a= gs= t_fight= t_raider= t_back= on= freed=` (members past the fewest that win sent back to the body) | [army.md](army.md) |
| `[ANV-POST] all let go` | army.rs (`Army::out`) | `n=`: the army whole goes out and the rest, less the posts kept, would not: the posts end. While the rest still goes out the posts stay on their raiders (v1a43: 21 let-go and re-send pairs while single Incisors took 23 extractors). A guard is not sent where the keeping rule would let it go (the walk-back test), and a chase that loses where the raider stands is judged where the post was sent | [army.md](army.md) |
| `[ANV-ARMY] ... held:` | army.rs (`Army::held`) | the body, on its way out (`attack` or `raid`), keeps its choice while nothing of theirs was seen or gone and none of ours was lost since it set out: a fresh reckoning of what is unseen does not turn a march. Ends at the target (within our reach), at any new sighting or death, at a retreat or an intercept. |
| `[ANV-ARMY] ... walk=<why>@<way left>` | army.rs (`kept_front`, `walk_after`) | why the walk to the front it was sent to goes on or ends: `on` (goes on), `best` (it is the best front anyway), `there` (within its reach), `elsewhere` (more is met at the best front than could come to this one), `unpaid`, `gone` (no such front any more). No word: it was on its way to no front. Until 2026-12-28 only `walks on` was said |
| `[HARNESS] side_fell` | the harness widget | `f= team=`: a side lost its last Commander, the game's end; the `decided` lines just before it are every team at that moment. Team games up to v1a114 have none, and their `decided` marks only the first Commander's death |
| `[HARNESS] side_out`, `place` | the harness widget | FFA only. `side_out f= team= left=`: another side lost its last Commander and the game goes on with `left` sides; no `decided` lines then. `place k of n`: ours fell with others standing; `RESULT winners=` names the teams still standing |
| `[ANV-DECIDE]` | econ.rs (`decided`) | what a builder's choice found short and the kinds it weighed. An energy shortage is told with when it begins, for how many seconds, and the forecast's length (`from 755 s for 263 s of 1018`); one that can wait for the next choice (`energy_due`) stands behind `against energy` and no energy maker is weighed for it |
| `[ANV-BELOW]` | econ.rs (`jobs`) | `u= no job of: <kind>:<reason>`: `killed[x,z]` its place is in the reach of what killed a frame of ours, `refused[x,z]` the engine refused that place, `ground[being read]` the round's work ran out first. `u= below nothing: <kind>@x,z v= face= <note>`: what a decision found below nothing (was a second `[ANV-DECIDE]` line); a lab's note ends in `con=<kind>[...]` for each constructor kind we have none of: what it would do (`best=`, its best spot's `v= tt= kept= worth=`, `life=`); `u= no job of: <kind>:nosite|:unpriced,...`: the decided kinds that gave no job, the site search finding none or the kind's own test ruling it out before a site | [builders.md](builders.md); its `split=` ends in `fight= m= e= tried=`: the fighters alone, the metal and energy weighed, and each constructor kind's best split (`none` where no job of it pays) |
| `[ANV-CLAIM]` | mod.rs (`on_created`) | `u= <kind> at (x,z) void: #id <kind> went up on its ground`: a builder's claim ended by another building landing on its site | [builders.md](builders.md) |
| `[ANV-POST] dropped ... not worth it` | army.rs | `save= loss= held= a= gs=`: a kept post whose save no longer pays for its loss and the members' time | [army.md](army.md) |
| `[ANV-SKIP]` | army.rs:5158 | the post's fields with `react=` and `stand=`: a post not sent | [army.md](army.md) |
| `[ANV-HUNT]` | army.rs:3653 | `<name> #raider at (x,z) n= saved= loss= t= us= them= stayed=`; `them` counts the known armed foes whose guns cover the hunters' way too; `saved` and the fight in `loss` are at the hunt's chance to catch, read from our last hunts alike in walk and strength (`catch_share`), the walk away whole; `razed=came/told`: what raiders razed of the tours told for the time they had, the share the razing counts at (`Razes`); `parts=[raider, builder's work, pack, razing, free spots denied, catch share, share of the pack that hunts of packs like it kill (`pack_share`), 0]` | [army.md](army.md) |
| `[ANV-EWAKE]` | mod.rs:2433 | `store= at=`: the energy store reached what a held plant was short, and the next round decides it again (`e_wake`) | [economy-sim.md](economy-sim.md) |
| `[ANV-NUKE]` | mod.rs (`on_damaged`) | `weapon <id> landed on #u`: a nuke of theirs known by its blast, its launcher seen or not (`Brain::nuked`) | [architecture.md](architecture.md) |
| `[ANV-HUNT] end` | army.rs:2977 | `#hunter on #raider <reason>`; `called off for the defence against #raider` (a post took hunters of it, `called_off`); `weighed again (<why>): none` or `now on #n`, why = `its raider is gone`, `a hunter died`, `N s old, N new elsewhere`, or `N new in its fight, N known before` (known to us when the hunt was weighed) | [army.md](army.md) |
| `[ANV-MEND]` | brain/mend.rs (`mend_send`, `mend_serve`) | `#id kind hp= to #repairer turret\|builder walk= secs= gain= earns= t_die= lasts= under=`: a hurt fighter sent to be repaired: its share of health, the walk and the repair in seconds, what going gains over staying (metal-eq), what it earns a second out of a fight, the seconds it lives under the fire on it now, the seconds its target still stands, the seconds of the walk in reach of their guns. `#id over: whole\|dead\|no repairer\|too long hp= by= off= told=`: how the trip ended, how far out of the repairer's reach it was and the seconds since its repair was ordered |
| `[ANV-HUNT] stay` | army.rs `hunt` | `n=<hunters> on #raider (<why it was weighed again>)`: no better work was found for them and they still beat what is there, so they stay (`stays_on`) | [army.md](army.md) |
| `[ANV-HUNT] left` | army.rs:3684 | `<name> #raider at (x,z) <why>`; `no win with k of n: nearest n= t= us= them=` gives, of the sizes asked, the fight nearest to won: hunters, seconds until all are on the raider and both sides' strength there | [army.md](army.md) |
| `[ANV-RAIDP] sent` | army.rs:2033 | `n= of <free> to (x,z) v= <note>`: a raiding party sent at an extractor of theirs we know, its walk round their towers | [army.md](army.md) |
| `ally=v:T2/0/legavp/341s` on a lab's option | jobs/lab.rs | what constructors from our allies' labs would be worth instead, and each lab known: team, unit id (0: coming), kind, wait | |
| `here=` in the `[frame_risk=` part | econ.rs | the raiders in sight that can be at the site with the first (`raiders_by`) | |
| `turn= reach= raid=` in the `[frame_risk=` part of an option | econ.rs | when a raider we see and any raider can be at the site (s), and the raid reckoned with there, by kind | |
| `yard=` on a turret's option of `[ANV-PICK]` | jobs/nano.rs `yard_worth` | what the turret is worth to the buildings in its reach, brought sooner; the larger of it and the lab's share counts | |
| `crew=a/b` on an energy option of `[ANV-PICK]` | jobs/energy.rs, `crew_for` in jobs/nano.rs | the build power of the mobile builders that would come to help, and what their own jobs lose by it (in the price) | |
| `pace=` on `[ANV-GATHER]` | army.rs `raid_gather` | the unit whose speed the party keeps to the next stop, the others guarding it; -1 on the last way to the building | [army.md](army.md) |
| `[ANV-RAIDP] f=… blind` | army.rs `raid_party` | no attack or base call can be weighed: their Commander's kind is not known. Any other three minutes without an `[ANV-RAIDP]` line fail the gate `silent` | [army.md](army.md) |
| `[ANV-RAIDP] sent` note | army.rs | `t_c=` seconds the extractor is forecast to stay gone (their builder's walk and build time) | [raid-model.md](raid-model.md) |
| `[ANV-CLAIM] f=` | mod.rs (`their_inc`) | `n= at=x,z,second;… eager= looked= taken=`: their extractors forecast, when their number changes | [raid-model.md](raid-model.md) |
| `legs=[(x,z):clear,…]` on `[ANV-RAIDP] … sent` | army.rs `raid_party` | each place the party waits at on its way, the goal last, and how far it lies out of the nearest known tower's reach (below nothing: inside it) | [army.md](army.md) |
| `[ANV-HUNT] f=… claimed #raider: …` | army.rs `hunt` | a hunt that is off for this round: an ally's goal took one of its new hunters in the same moment (`team::claim`) | [army.md](army.md) |
| `[ANV-HOME] f=… N ordered to (x,z) units=[…]`, `… over at (x,z), N still on it` | army.rs `home_send`, `home_follow` | fighters ordered to a threatened base, and the end of that call: its group gone from our ground, or out of sight past the time they were due there | [army.md](army.md) |
| `[ANV-LENT] f=… N of M allied hands left the goal` | army.rs `goal_told` | allies' units a goal lost since the last read: how many their armies tell free no more (dead, or other work), how many are bound to a raider, with up to four of those as `#unit:raider` | [army.md](army.md) |
| `[ANV-RAIDP] f=… claimed n= to (x,z)` | army.rs (`team::claim`) | a goal was not sent, as another of our AIs took some of its units in the same moment; weighed again at the next look | [army.md](army.md) |
| `[ANV-RAIDP] f=… home` / `kept` / `stay` | army.rs `home_calls`, `home_asked` | the goal is ended / not begun, as a base of ours needs its party; `stay`: it goes on, with the reason at the end, once per change of reason, for the largest group (`those at hand win`; `those bound there win` until v1a219; `lost with the party too`, `the goal takes more`): `n= at=(x,z)` where the group stands, `foes=` its units, `near=` our and our allies' guns that reach it, or whose own order brings them there in time, and our own free ones that can be (an ally's in reach counts once), `of` all fighters asked, `now=` seconds until the party is there `after=` until it would be back from its goal `saved=` worth that falls between the two `left=` worth the goal still has to take `called=` how many of the party are called, the fewest that win there: the others go on where they still beat what is known at the spot | [army.md](army.md) |
| `[ANV-RAIDP] home/kept … met=` | army.rs `home_calls` | how many more of theirs the call counted on the straight way of those called |
| `[ANV-RAIDP] end` | army.rs:1764, 1652 | `n= at (x,z) spot (x,z): beaten where it stands\|the target is gone`, `odds=` the chance it is beaten there, `party=` what it is worth; `the party is dead` | [army.md](army.md) |
| `[ANV-RAIDP]` the side's goal (2026-12-28) | army.rs `raid_party` | `units=` who goes, allies' too (since v1a203); `worth=a/b` by the book / as forecast, its buildings and the defenders killed there; `fell=` the defenders' part of it (since v1a202), `loss=a/b` the same, `field=n/m` buildings of the field taken on of those standing together, `allies=` units of allied armies called, `held=` what its members would have earned meanwhile (`away_rate`). `on n= to (x,z): razed= , N left of the field`: it goes on to the next building. `end … razed=`. Every `sent` and `none` closes with `largest=<worth> in <buildings> at (x,z): <verdict>`: the largest field known and why it is or isn't the goal | [army.md](army.md) ; `pool=<our members>+<allies told> away=n(mend/hunt/goal/lent/escort/rest) bound= foe= beaten=`: who was no candidate, and why |
| `[ANV-LENT]` | army.rs `lent_step` | `N of ours to an ally's goal, M before`: our units an allied army's goal has called | [army.md](army.md) |
| `[ANV-RAIDP] on` | army.rs | `n= at (x,z) spot (x,z): odds= party=`: the party goes on though something that beats it may be there; told at each higher chance | [army.md](army.md) |
| `[ANV-RAIDB]` | army.rs (`raid_close`) | `party of n weighed worth= loss= spot=known\|held\|empty\|unseen: took= lost=; all so far …` (of the whole side): a party set against what it did; every party sent should have one (`unclosed` gate), also one that died to the last unit | [army.md](army.md) |
| `[ANV-TEAM] leader` | team.rs (`hands_over`) | only in a test game with one leader (`ANV_ONE_LEADER`): `leader=` its team, `gave #<unit> took=` whether the engine gave it; `left m= e=` what is still in our store, once a minute |
| `[ANV-TEAM] send` | team.rs (`share`) | `m=` or `e=` amount, `to=` the ally's team, `price=` what one more is worth to it, `ours=` to us, `lack=` what its jobs still miss, `spare=` what ours never touch: metal or energy sent to an ally. Closed by `share_close.py` |
| `[ANV-TEAM] buy` | team.rs (`buy`) | `<def> from=` the ally's team, `lab=#`, `net=` metal it is worth over its cost, `worth=` that for each metal, `wait=` s until the lab is free: a constructor asked of an ally's advanced lab; `lost`: that lab is gone, or what it built for us died in it. Closed by `lab_close.py` |
| `[ANV-PACED]` | command.rs (`next_phase`) | a lab's unit given at a pace below the lab's own power, the only one its energy pays: the power it is built at of the power on it, the seconds told. The lab is on low until its next unit. With `u=`: a builder putting up a lab for a team that has none (econ.rs `issue_job_as`, `Brain::e_frame`), on low until its next order |
| `[ANV-TEAM] pay` | team.rs (`pay`) | `m=` or `e=`, `to=`, `left=` still owed: a part of the constructor's price sent to the lab's owner, from the order on: each second while the debt is among the work that runs first (`pay+` in `[ANV-PRIO]`, `pay-` when it no longer is), else what the store has spare every 10 s |
| `[ANV-TEAM] gave`, `got` | team.rs (`deliver`, `received`) | the constructor handed over: `#id to= took=` (the engine agreed); at the buyer `after=` s since it asked |
| `[ANV-TEAM] wish` | team.rs (`tell_wish`) | `<def> worth= metal= allies=[..] gains=[..] pM= con=[..]`: the best constructors this team would order of an ally's higher-tier lab, what they are worth over their cost and the metal they take (`worth=0` too, with the reason); `allies=` what the others told. The lab's own line has `asked=`, the part of it that lab counts; `gains=` what each further one adds, `con=` the jobs the first was weighed by; in `con=`, `purse=<held>+<a second>` is what pays its jobs (metal-eq, `crew_takes`) and `new=` the jobs the first one takes, `<gain>>[later gain]@<begun at>` |
| `[ANV-TEAM] coming` | team.rs (`tell_labs`) | `[<lab>@x,z:<seconds at full pace>]`: our own labs under way as told to our allies, walked to or at the frame, logged as the kinds change |
| `[ANV-TEAM] help` | army.rs (`hunt`) | `#id kind at (x,z) n=`: fighters sent against a raider at an ally's buildings, told once a raider. Closed by `help_close.py` |
| `[ANV-TEAM] joint` | army.rs (`hunt`) | `#id kind at (x,z) ours= called=<ids> us= them= saved= loss= t=`: a raider answered by our fighters and our allies' as one force: ours that go and the allied units called. The free fighters and the calls are told between our teams as `Anv_allyFree` (its last value: -1 free, a raider's id on a joint hunt, -2 less the raider's id at a post) and `Anv_allyCalls`. A refused hunt's `loss_parts` tell `front=` (what the line loses without the hunters) and `posts=` (what the posts they leave were sent to save), both part of `away=`. Whether they are there together: `hunt_arrive.py`; the odds and `loss=` (an average over hunts that miss their raider too, not one fight's loss) are not closed yet |
| `[ANV-TEAM] joint post` | army.rs (the post round) | `#raider at (x,z) ours= called=[ids] save= loss=`: a post our team can't win alone, held together with allies' free fighters |
| `[ANV-TEAM] joins`, `leaves` | army.rs (`hunt`) | `#unit on #raider`: at the called team, its unit goes on or leaves an ally's joint hunt |
| `[ANV-BOMB] send` | bomb.rs (`bomb_run`) | `<building>#id at (x,z) n= members= worth= loss= lost_out= hp= pass= rate=`: a bomber run and its forecast in metal; `lost_out` = bombers lost before the drop | [army.md](army.md) |
| `[ANV-BOMB] end` | bomb.rs (`bomb_close`) | `#id gone= left=x/n … value= known= unseen= rate=`: the run closed. `value` = one bomber's metal, `known` = damage the known guns account for, `unseen` = damage they don't, `rate` = what every later run adds per second of flight | [army.md](army.md) |
| `[ANV-BOMB] wait` | bomb.rs | `wing= targets= guns= unseen= short=`: why no run went; `short=#id need=` = a target that pays with more bombers, `none` = no number pays | [army.md](army.md) |
| `[ANV-CANNON]` | eyes.rs | `f= #gun fires at #building (x,z) worth= secs= known=`: what a long-range cannon is told to shoot, its worth and the seconds it takes to raze. In a pick, `cannon`: `razes= in= of=<buildings in reach> have= eShot= left=` | [how-it-decides.md](how-it-decides.md) |
| the job note of an extractor | jobs/mex.rs | `open_m=` metal of the spots open to us; `ally=` seconds until an ally is forecast to take this spot (each second after counts by the odds it is still free, `ally_leaves`) (nearest ally's side) | [builders.md](builders.md) |
| `[ANV-RAIDP] none` | army.rs:2057 | `free= towers= buildings= extractors= on spots= lost at= worth under loss= why: no search kept\|freed= gone= new=`: why no party went, and what changed since the last search | [army.md](army.md) |
| `[ANV-RAIDP] killed` | mod.rs:4352 | `#id <name> at (x,z): the nearest member d off`: a building of theirs killed while a party was out | [army.md](army.md) |
| `[ANV-WEDGED]` | army.rs:2241, 1852 | `#u <name> at (x,z) moved d of D (speed x delay) from (x,z), N short of (x,z)`; `#u free` | [army.md](army.md) |
| `[ANV-SCOUT] send` | `Brain::scout` | `<name>#id to (x,z) t= cost= net= told= book=found/told life= bld= guessed= seen= looked= bases=a/b allies=` (`allies`: our allies' scouts under way; `bld`: the part of `guessed` that is buildings) | [scouting.md](scouting.md) |
| `[ANV-SCOUT] end` | `Brain::scout`, `scout_fell` | `#id at (x,z) d= los= seen= labs=[...]`; `#id dead at (x,z) on the way to (x,z) seen= trail=` | [scouting.md](scouting.md) |
| `[ANV-SCOUT] booked` | `scout_close` | `told= found= died=`: a look ended; `found` is what this scout saw first itself | [scouting.md](scouting.md) |
| `[ANV-SCOUT] held` | `Brain::scout` | `#id every road held, to (x,z) first, by N dead`: why this member is not sent, once until its place or the dead change | [scouting.md](scouting.md) |
| `[ANV-COVER]` | army.rs (`check`) | each minute: `radar=lit/all radars= dark= look= theirs=`: the metal of our buildings inside a radar of ours over all of it, the radars standing, the buildings outside every radar, the seconds since a building of theirs was last in sight (-1: never) and how many of theirs we know. Read by `tools/decision_gate.py` (`scouting`, `radar`) |
| `[ANV-CARE]` | army.rs (`check`) | each minute: `mex= hurt= hurt_n= builders= repairing= reclaiming= idle= rez= turned= stance=`: (`turned`: their units of kinds we lost over what we lost of those kinds, by metal) our extractors standing, the metal of hit points missing on finished things not hit for a minute and their count, our builders outside the army and how many repair, reclaim (or raise) or have no job, our resurrectors, the army's stance. Read by the `extractors`, `repair`, `idle` and `wrecks` gates |
| `[ANV-GO]` | econ.rs (`issue_job_as`) | every job given: `u= <kind>@x,z v= [held]`. Read by `tools/decision_gate.py` (`decide`: a decision carried out and no job given for it) |
| `[ANV-UNFINISHED]` | game.rs (`count_open`) | a 4th build order to one unit inside a game minute with none of its buildings finished meanwhile: `u= 4 builds ordered in N frames, none finished: <def>@x,z:f<frame> > ...`. A hard gate: it ends the game (`tools/stop_gates.py` unfinished) |
| `[HARNESS] idle` | zz_ai_test_harness.lua (`watchIdle`), examples/play.rs | a unit that can work with nothing to do for 2 s, once a spell: `f= team= u= <def>@x,z since=<frame>`. Never a lab being reclaimed. A hard gate on ours: it ends the game (`tools/stop_gates.py` idle) |
| `[HARNESS] spent f= team= ms= ai=` / `ms= part=` | once a game minute: what the engine's thread spent, by its own timers, on each AI (BARb's too) and on the 12 largest other parts. Ours think on their own threads: here is only the time the game stood for them, their thinking is `[ANV-TIME] total=`. Timers hold others inside them, so they are no sum |
| `[ANV-FOES]` | army.rs:5539 | each minute: `n= [name#id@x,z:seen L R ...]`, every enemy fighter we keep, with its last sighting and whether it is in sight (L) or on radar (R) | [army.md](army.md) |

The army's `[ANV-FORM]`, `[ANV-POST]` and `[ANV-SKIP]` lines are collected during a run and written when it ends.

## Self-assessment and timing

| Tag | Writer | Fields |
|---|---|---|
| `[ANV-CHECK]` | army.rs:5559 | every 60 s, read by `tools/check_game.py` and `tools/swing.py`: `t=Nm metal= energy= banked= army= enemyArmyKnown= ratio= moving= army_n= none= goal= killed= lost= idleBuilders= idleFactories= mInc= eInc= mex= ops= created= pulledBack= microContact= microFired= microNoReply= microOutranged= microIdleInRange= microStillHit= microShort= microStepped= microAimed=`. The `micro*` fields are unit-seconds this minute, counted in the micro pass (mod.rs:3825-3843); `microStepped` is the steps ordered, `microAimed` the targets given (`[ANV-AIM]`) |
| `[ANV-PLANARMY]` | econ.rs, est/hold.rs | `f= from= pace= stand= labs=`: the fighters still to come, set by the order search and renewed when a building of ours goes up or is lost or another number of labs draws: a planned lab's turn to the army and pace, and what the standing labs make (metal/s). Closed by `tools/army_close.py` |
| `[ANV-PLANCON]` | command.rs | `f= lab #id <name> begun= secs= share=`: a constructor given to a lab, the seconds it takes from the fighters and that lab's part of our labs |
| `[ANV-WALK] ... walks on: its site is the one job it has` | econ.rs | a walk weighed again and kept, no other job offered (it was stopped and sent to the same place again) |
| `[ANV-WALK]` | army.rs:5611 | after each check: `sum= n= id:job@dist s= age= ...`, each builder's claim on our metal (rs105) |
| `[ANV-TIME]` | mod.rs:2434, 1573 | each minute: `world= safety= builders= factories= army= total= own= enemies= worst= over= worst_at= worst_parts=a/b/c/d/e worst_jobs=`; then `jobs ms/calls: <part>=ms/n ... <kind>@<who>=ms/n`. `worst` is the slowest frame, `over` the frames over 1000/30 ms; see [frame-budget.md](frame-budget.md) |
| `[ANV-PANIC]` | lib.rs:60 | a Rust panic with its backtrace |

`[ANV-IDLE]` is no longer written; the micro counts in `[ANV-CHECK]` took its place.

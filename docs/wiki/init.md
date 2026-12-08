# Before the game: `Brain::new`

[Back to the tree](index.md)

`Brain::new` (mod.rs:704) runs once, from `engine::start` (engine.rs:36, the call at engine.rs:40), before the start
position is chosen (`choose_start`, engine.rs:60, [start.md](start.md)). It decides nothing a unit does. It sets up the
facts every later decision reads.

| Step | What it sets | Log | Citation |
|---|---|---|---|
| Unit facts | every def through the bridge (`defs.rs`): cost, hp, speed, range, weapons, build options, `e_per_m` (energy per metal, from the converter's rate) | `[ANV-DEF] <name> hp= m= e= spd= los= armor= cat= w=` (mod.rs:528) for every armed or mobile def that is not a lab, towers included; the D-gun shows as `manual:eN` | rs091 (Levelers killed 27 of ours, nothing in the log said what a Leveler is), rs177, rs182, rs188 |
| Commanders | `our_com`, `their_com` (the other side's commander def, from the lobby's faction), `their_t1` (what their commander and its labs build); `learn_commander` (mod.rs:692) replaces a guess with the commander seen | `[ANV-INIT] core-rs <ver> defs= spots= map= ourCom= theirCom= theirT1= ePerM= start= ourLabs=` (mod.rs:1140) | |
| Metal spots | the engine's spots, empty `(0,0)` entries dropped; a spot an extractor does not fit on is moved to the nearest buildable site inside the extractor's reach | `[ANV-SPOT] ... moved to` / `none fits` (mod.rs:564, 477), `[ANV-SPOTS]` | rs109, rs110 (Hooked: corner spot (3024,48) never offered; players build at (2992,112), replays f644ae.., f2b2c4.., 1415ee..) |
| Tidal sites | for each tidal generator the commander builds, every point of the map on the engine's 16-elmo build grid that is water (height below 0) and where `can_build_at` lets it stand, thinned to footprints that don't overlap: each point is one generator beside the others (mod.rs:807-849) | `[ANV-TIDE] <name> can stand at N points: (x,z) ...` | rs109 (the pond 1800 away was never searched); rs219, rs220 (stepped by the whole footprint the Hooked pond gave 2 points; winners put 4-5 there, 1415ee.. TM_SlickLikeVik, f2b2c4.. thompha) |
| Energy rates | `e_rates`: the energy a second of every static energy producer (`econ::energy_rate`), read by the start's places and payback rate | | rs223 |
| Reach | the move types that have a path between the two start boxes (path length between the box centres); the enemy mix only counts units that can reach us (or fly) | `[ANV-REACH]` | rs092 (Sea Snakes and Hydras in the prior on Comet Catcher) |
| Slope map | a grid of slope per map square; lab sites read it for the door lane ([labs.md](labs.md)) | `[ANV-SLOPE] squares= max= sloped= labs' least climb:` | |
| Their likely start | best reply chain (mod.rs:1146-1195), see [start.md](start.md#their-start) | `[ANV-THEIRSTART] likeliest:` (top 8), `box centre ... assumed start ... v= cands=` | rs095, rs128, rs131 |
| Caches | the per-frame caches the picks and the army read (path, spot hold, constructor value, fighter values, raid strength); timed in `[ANV-TIME]` ([frame-budget.md](frame-budget.md)) | | rs264 |

**Deterministic maps.** Every hash map and set of the brain is `crate::det::HashMap`/`HashSet` (det.rs): the standard
hasher (SipHash) with fixed keys instead of a random seed per process. A walk over a map visits its entries in the same
order every run, so float sums round the same way and ties go to the same entry: the same tape replayed gives the same
picks, and the same game plays the same on two machines (rs267 team 1 decide: two runs of one binary differed in 318
log lines before). No decision depends on chance (CLAUDE.md §2).

`enemy_home` starts as the enemy box centre, or the map centre when there is no box (mod.rs:891), and is replaced by
the reasoned start when one is found (a value above `f32::MIN`, negative values included, rs128). `home` is set when
the commander is finished (`on_finished`, mod.rs:2902; the assignment at mod.rs:2952, when we own exactly one
commander).

At the first frame `on_frame` reads the starting store (`[ANV-INIT] f= startMetal= startEnergy=`, mod.rs:1684),
because the engine hands it out after init. `start_m` feeds the enemy estimate ([army.md](army.md)).

```mermaid
flowchart TD
    Start["engine::start engine.rs:36"] --> New["Brain::new mod.rs:704"]
    New --> Defs["unit facts from the bridge and e_per_m"]
    Defs --> LogDef["log ANV-DEF per armed or mobile def"]
    New --> Coms["our_com their_com their_t1"]
    New --> Spots["metal spots: drop 0,0 and move to a buildable site"]
    New --> Tides["tidal stands on the 16 elmo grid in water"]
    New --> Rates["e_rates per energy producer"]
    New --> Reach["move types with a path between the boxes"]
    New --> Slope["slope map for lab door lanes"]
    Spots --> Their["their likely start: best reply chain"]
    Tides --> Their
    Rates --> Their
    Their --> Home["enemy_home and their_starts"]
    Home --> LogThem["log ANV-THEIRSTART"]
    New --> Choose["choose_start engine.rs:60"]
    Home --> Choose
    Choose --> Frame0["first frame: start store read, ANV-INIT f="]
    Frame0 --> Finished["on_finished sets home"]
    click Their "#start"
    click Choose "#start"
    click Slope "#labs"
    click Home "#sight"
```

# Before the game: `Brain::new`

[Back to the tree](index.md)

`Brain::new` (mod.rs:214) runs once, from `engine::start` (engine.rs:32), before the start position is chosen. It
decides nothing a unit does. It sets up the facts every later decision reads.

| Step | What it sets | Log | Citation |
|---|---|---|---|
| Unit facts | every def through the bridge (`defs.rs`): cost, hp, speed, range, weapons, build options, `e_per_m` (energy per metal, from the converter's rate) | `[ANV-DEF]` per armed mobile unit (hp, m, e, spd, los, armor, cat, weapons) | rs091 (Levelers killed 27 of ours, nothing in the log said what a Leveler is) |
| Commanders | `our_com`, `their_com` (the other side's commander def), `their_t1` (what their commander and its labs build) | `[ANV-INIT] ... ourCom= theirCom= theirT1= ePerM= start= ourLabs=` | |
| Metal spots | the engine's spots, empty `(0,0)` entries dropped; a spot an extractor does not fit on is moved to the nearest buildable site inside the extractor's reach | `[ANV-SPOT] ... moved to` / `none fits`, `[ANV-SPOTS]` | rs109, rs110 (Hooked: corner spot (3024,48) never offered; players build at (2992,112), replays f644ae.., f2b2c4.., 1415ee..) |
| Tidal sites | every point where each tidal generator can be built, over the whole map | `[ANV-TIDE] <name> can stand at N points` | rs109 (the pond 1800 away was never searched; players put 3-4 there by 0:34-1:30) |
| Reach | the move types that have a path between the two start boxes; the enemy mix only counts units that can reach us (or fly) | `[ANV-REACH]` | rs092 (Sea Snakes and Hydras in the prior on Comet Catcher) |
| Slope map | a grid of slope per map square; lab sites read it for the door lane ([labs.md](labs.md)) | `[ANV-SLOPE] squares= max= sloped= labs' least climb:` | |
| Their likely start | best reply chain, see [start.md](start.md#their-start) | `[ANV-THEIRSTART] likeliest:` (top 8), `box centre ... assumed start ... v= cands=` | rs095, rs128, rs131 |

`enemy_home` starts as the enemy box centre, or the map centre when there is no box (mod.rs:351), and is replaced
by the reasoned start when one is found. `home` is set when the commander is finished (`on_finished`, mod.rs:1030,
when we own exactly one commander).

At the first frame `on_frame` reads the starting store (`[ANV-INIT] startMetal= startEnergy=`), because the engine
hands it out after init. `start_m` feeds the enemy estimate ([army.md](army.md#their-army-enemy_ctx-armyrs331)).

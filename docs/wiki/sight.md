# What we know of the enemy

[Back to the tree](index.md)

Everything here runs in `on_frame` on each slow update (every 15 frames, 0.5 s), before any decision, or in the
damage event. The decisions read only this memory: what our units see or hear, plus what can be inferred (their
faction, their start, the clock).

## Memory (`world.rs`)

- `world.refresh(g)` reads every enemy in our sight or radar. Each remembered enemy keeps its def, last position,
  velocity, frame seen, `los`, `radar`, `building`, hp.
- **Uncertainty** (world.rs:63): `speed x seconds since seen`. A blip of unknown def uses the fastest ground unit's speed.
- **Forgetting a mobile enemy** (mod.rs ~674): when the whole disc it can have reached since it was last seen lies in
  the sight of our finished units and it is not there. A player looking at the spot knows (rs069: a dead Grunt was still
  intercepted 14 s on; 17 of 43 skip targets at f=21600 already dead).
- **Their commander** (mod.rs ~704): one unit, known to exist. Remembered at a spot we see now and not there, the memory
  is dropped and it is taken to stand at their start until seen again.
  `[ANV-HEARD] f= their commander #id not where last seen: at their start until seen`. (rs157: the army's target flipped
  every 2-4 s between the memory and their start for 10 minutes; rs154: 27 units stood 2.5 min on the memory.)
- **Gone without an event:** `[ANV-GONE]` (world.rs:153).
- **Killed:** `on_enemy_destroyed` (mod.rs:1428) removes it and adds its metal to what we killed.

## Hearing an unseen shooter (`on_damaged`, mod.rs:1221; `hear_shot`, mod.rs:1298)

**When:** one of our units is hit by an attacker that is neither in our sight nor on radar.

1. The hit is recorded (`world.damaged`) in value terms: damage x (unit value / unit hp). Safety reads these hits
   ([safety-retreat.md](safety-retreat.md)). The farthest distance an attacker hit from is kept (`hit_reach`).
2. The weapon's carriers are listed once per weapon: `[ANV-HEARD] unseen weapon W on #u: carriers ...`.
3. If any carrier is mobile, nothing more is placed. If all are buildings: the most valuable carrier is taken as the
   shooter, and a **ghost** is made: the cells (a grid of the carrier's footprint) within that weapon's range of the
   hit unit and out of our sight. A second hit from the same weapon keeps only the cells in range of both. The ghost
   stands as an enemy at the mean of its cells.
   `[ANV-HEARD] <name> at (x,z) cells=N from a hit at (x,z) reach=R`.
4. A radar blip that hits us is given the def of the most valuable unit carrying that weapon.
   `[ANV-HEARD] blip #id at (x,z) read as <name> by its weapon`.

**Ghost update** (`update_ghosts`, mod.rs:1403), each slow update: cells now in sight are removed; when none are left, or
a seen enemy of the same def stands within range of a cell, the ghost is removed. `[ANV-HEARD] #id gone`.

## Their metal income (mod.rs ~729-850)

`their_m_inc` = the largest of:

- **seen:** the metal of each of their extractors we have seen, plus their commander's make;
- **commander chain:** their commander walking from `enemy_home` in a straight line, nearest free spot first, building
  each extractor, up to now (spots under our extractors or seen empty within one extractor build time are not free);
- **mirror:** our peak income so far, capped by what the free spots plus their commander's make can give.

`their_income_total` adds `their_m_inc x 0.5 s` each slow update. It feeds the enemy estimate
([army.md](army.md#their-army-enemy_ctx-armyrs331)).

## Where their base is (`refine_enemy_home`, mod.rs:990)

- When any of their labs is seen: `enemy_home` = the mean of the labs' positions.
- Otherwise: the likeliest of `their_starts` ([start.md](start.md#their-start)) that no scout look has ruled out
  (a look rules out its sight radius plus their commander's build distance around where the scout stood).
- With neither, it stays where it was (at first the reasoned start; without boxes, the map centre).

Every distance-based decision (meet time, raid clocks, the midline that marks "their side", attack targets at an
unseen commander) reads `enemy_home`.

## Spots looked at

Each slow update every metal spot inside the sight of a finished unit of ours has `looked` set to now. The raid on an
unseen extractor ([army.md](army.md#the-options-the-best-value-per-second-wins)) and their income estimate read it.

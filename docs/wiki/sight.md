# What we know of the enemy

[Back to the tree](index.md)

The memory is kept in two places:
- the slow pass of `on_frame`, every 15 frames (0.5 s; see [frame-budget.md](frame-budget.md)), before any decision;
- the damage, capture and destroy events.

Decisions read only this memory. It holds what our units see or hear, plus what a player can infer: their faction, their
start box, the clock. The army tick does its own `world.refresh` too, so it acts on what is in sight in that frame.

```mermaid
flowchart TD
  Refresh["world.refresh: every enemy in sight or radar"] --> Known{"seen before?"}
  Known -->|"yes"| Def["known def kept on radar"]
  Known -->|"never"| Blips["read_blips: def by top speed and ground"]
  Def --> Captures["captures: a capture read as fire"]
  Blips --> Captures
  Captures --> Gone["forget the mobile ones proven gone"]
  Gone --> Com["their commander not where last seen: at their start"]
  Com --> Ghosts["update_ghosts: cells we now see removed"]
  Ghosts --> Income["their metal income: seen, chain, mirror"]
  Income --> Looked["spots in sight marked looked"]
  Looked --> Home["refine_enemy_home: labs, buildings in their box, starts"]
  Hit["on_damaged: a hit on ours"] --> Rec["hit recorded, hit_reach kept"]
  Rec --> Unseen{"shooter unseen?"}
  Unseen -->|"only buildings carry it"| Ghost["ghost: cells in reach, out of sight"]
  Unseen -->|"a blip"| Weapon["blip read by its weapon"]
  Home --> Users["safety, raid model, army"]
  Ghost --> Users
  Weapon --> Users
  click Home "#start"
  click Users "#raid-model"
  click Rec "#safety-retreat"
```

## Memory (`world.rs`)

- **`world.refresh(g)`** (world.rs:229) reads every enemy in our sight or radar. Each remembered `Enemy` (world.rs:65)
  keeps its def, last position, velocity, frame seen, `los`, `radar`, `building`, hp, and two radar fields: `top`, the
  fastest it was ever measured moving, and `by_speed`, set when its def is read from that speed.
  - The engine gives a blip its true velocity; only its position carries the radar error.
  - `refresh` also drops our own units the engine no longer knows (`[ANV-GONE]`, world.rs:443; rs116) and those now on
    another team (`[ANV-CAPTURED]`, world.rs:431; rs194).
- **A unit seen once is known on radar** (`known`, world.rs:142): what each unit of theirs was when last in sight. A
  memory dropped and found again on radar comes back as what it is, not as a dot read by its speed, as the engine shows
  it to a player. rs260 f=7995: their commander, known at f=2925, came back as a dot read as a Pounder; 18 of ours were
  lost to it 6:27-7:20.
- **Uncertainty** (world.rs:91): `speed x seconds since seen`. A blip of unknown def uses the speed of the fastest unit
  the caller names (their fastest ground option in `raid_by` and `foe_reach`, the game's fastest ground unit in the
  forgetting below).
- **Forgetting a mobile enemy** (mod.rs:1681) happens when the whole disc it can have reached since it was last seen lies
  in the sight of our finished units and it is not there. A player looking at the spot knows. rs069: a dead Grunt was
  still intercepted 14 s on; 17 of 43 skip targets at f=21600 were already dead.
- **Their commander** (mod.rs:2061) is one unit, known to exist. Remembered at a spot we see now and not there, the
  memory is dropped and it is taken to stand at their start until seen again (`raid_by` walks it on its build route
  then; [raid-model.md](raid-model.md)). This logs `[ANV-HEARD] f= their commander #id not where last seen: at their
  start until seen` (mod.rs:2081).
  - rs157: the army's target flipped every 2-4 s between the memory and their start for 10 minutes.
  - rs154: 27 units stood 2.5 min on the memory.
- **Their commander's kind** (`learn_commander`, mod.rs:692) is set from any commander of theirs we have seen, and their
  tier-1 options (`their_t1`) are read from it.
- **Killed** (`on_enemy_destroyed`, mod.rs:4323; `enemy_destroyed`, world.rs:642):
  - The unit leaves the memory and goes into `died`, and its value is added to what we killed.
  - It also goes into `dying` until a list from the engine leaves it out. A killed unit stays in the engine's lists
    until its death script ends (Recoil `CUnitHandler::DeleteUnits`), so `refresh` skips it while it is still listed.
    One id is one unit at a time, so the first list without it frees the id. Before this, a corpse listed a frame later
    was taken back as a new enemy and remembered where it died for good. gate14: 61 re-adds, among them the extractor
    #28556 their Rezzer raised on our spot (2432,3744), killed at f=12134. It stayed the army's attack target until
    22:40 and flipped with their commander 44 times.
  - Their army's metal is added to `killed_army_m`, by kind in `killed_kinds` (the raid model counts these kinds as what
    they make; rs171). A builder's metal goes to `killed_builder_m`.
  - A building of theirs that dies clears the raid paths (`forget_ground`).

## Blips read by their speed (`read_blips`, mod.rs:4103)

A blip is known by its speed, as a player reads a fast dot on radar as a raider (owner, 2026-12-01: "you can get the
unit from it's speed on the radar"). This applies to every blip not in sight that has been measured moving and that has
no def, or only one read by speed. The steps:

1. A unit can't go faster than its def's top speed. So the fastest the blip was measured (`top`) reads as the def
   whose top speed is the nearest at or above it.
2. That def is looked for among what their faction makes in tier 1, else among every mobile def.
3. Constructors count: a dot is whatever moves that fast (rs188: Construction Vehicles read as Lashers, and their army
   read 995 against a real 235 at 9:00).
4. Only what can stand where the dot is counts: a dot on land is no ship (rs226: two blips in BARb's base read as
   Riptides; their army read 2510 against a real 1755).
5. The read is made again as `top` grows. A blip never measured moving stays unknown.

This logs `[ANV-HEARD] f= blip #id at (x,z) read as <name> by its speed S` (mod.rs:4159).

## Captures (`captures`, mod.rs:3319)

A capture under way is an attack. A player sees the capture bar on their own unit. Each slow pass works it out like
this:
- the share of each unit of ours taken since the last read is worth that share of its max hp;
- that damage is recorded as a hit (`world.damaged`), so safety and the rescue answer it as they answer fire;
- the attacker is the nearest enemy that can capture, in sight or on radar.

This logs `[ANV-CAPTURE] f= #id at (x,z) taken=p (+d) by #attacker` (mod.rs:3388). The `UNIT_CAPTURED` event, or the
team change seen in `refresh`, then counts the unit as lost (engine.rs:305). rs194: the Cortex commander took our Tidal
and our Bot Lab, with no factory for 89 s, and no line of ours knew.

## A hit on ours (`on_damaged`, mod.rs:3453)

**When:** one of our units is hit. The steps:

1. **The hit is recorded** (`world.damaged`, world.rs:688) as `(frame, damage, attacker)` on the unit, and its value
   (damage x unit value / unit hp) goes into `unseen_hits` when the shooter was out of sight and radar and is no unit of ours or an ally's
   (`World::shot_unseen`; an ally's stray shot was kept as a foe there until 2026-12-27). Safety reads
   these hits ([safety-retreat.md](safety-retreat.md)). The shot is also measured for how much of a weapon lands
   (`landed_hit`, `[ANV-LAND]`).
2. **The farthest distance an attacker hit from is kept** (`hit_reach`). A tower on a height reaches farther than its
   def's range, and `tower_covers` reads that (rs136: a Guard 452 away killed 13 Tidal frames while every pick read
   `tw=0`).
3. **A blip that hits us is re-read by its weapon.** It is given the def of the costliest unit carrying that weapon. This
   happens when it has no def, or when its def was read by speed and can't fire that weapon: the speed fits many defs,
   the weapon few. Once named by its weapon, no speed reading replaces it.
   - rs270, rs271: their commander, read as a Leveler by its speed all game while its laser hit us, killed the Bot Lab
     at a Leveler's health in every risk read.
   - rs133: a Guard on radar and never in sight killed 91 Tidal frames.
   - This logs `[ANV-HEARD] f= blip #id at (x,z) read as <name> by its weapon` (mod.rs:3574).
4. **A shooter neither in sight nor on radar, and not ours, is heard** (`hear_shot`, mod.rs:4180). The engine names the
   attacker even out of sight (rs133); our own shots and blasts are left out (rs135).

## Hearing an unseen shooter (`hear_shot`, mod.rs:4180)

1. The weapon's carriers are listed once per weapon: `[ANV-HEARD] unseen weapon W on #u: carriers ...` (mod.rs:4202). No
   carrier means a death blast.
2. If any carrier is mobile, nothing more is placed: the unseen hits already count it where it struck.
3. If all carriers are buildings, the costliest carrier is taken as the shooter (rs132), and a **ghost** (world.rs:102)
   is made:
   - its cells are a grid of the carrier's footprint, within that weapon's range of the hit unit and out of our sight;
   - a second hit from the same weapon keeps only the cells in range of both;
   - the ghost stands as an enemy at the cell nearest the mean of its cells (`ghost_pos`).
   - This logs `[ANV-HEARD] <name> at (x,z) cells=N from a hit at (x,z) reach=R` (mod.rs:4291).

**Ghost update** (`update_ghosts`, mod.rs:4297) runs each slow pass:
- cells now in sight are removed;
- when none are left, or a seen enemy of the same def stands within range of a cell, the ghost is removed and logs
  `[ANV-HEARD] #id gone` (mod.rs:4319).

## Their metal income (mod.rs:2098-2243)

`their_m_inc` is the largest of three estimates:
- **Seen:** the metal of each of their extractors we have seen, on its spot, plus their commander's make (rs080).
- **Commander chain:** their commander walks from `enemy_home` to the free spot it reaches soonest, builds the extractor
  there, and goes on, as far as the clock allows (rs136). It is a player's commander: it puts up their quickest tier-1
  lab once and, with each extractor, the energy that pays its upkeep (their quickest energy per e/s). Without them the
  chain read 22.7 at 3:18 against 12.4 true at 3:00 (sim m1v1c); with them their earnings at 5:00 read about 5,500, as the
  truth's income gives (sim m1v1e). A step the chain would have finished before we looked at that spot and saw no
  extractor of theirs there is not counted: the commander was elsewhere then (its time still spent). Without it the chain
  read 43.3 at 8:00 against 22.7 true (v1a12); with it 29.5, and 45.6 at 12:00 against 50.0.
- **Mirror:** our peak extractor income so far (rs082), capped by what the free spots plus their commander's make can
  give (rs086).

The three are logged in the army note as `inc=x(seen= com= floor=)`; `check_game` prints the estimate next to the
truth (`their inc/true`).

A spot under our extractors is not free. Neither is one we have seen empty more recently than their quickest constructor
can raise an extractor (rs106).

`their_income_total` adds `their_m_inc x 0.5 s` each slow pass. It feeds the enemy estimate
([army.md](army.md#their-army-enemy_ctx-armyrs467)).

## Spots looked at (mod.rs:1683)

Each slow pass, every metal spot inside the sight of a finished unit of ours has `looked` set to now. These read it:
- the raid on an unseen extractor ([army.md](army.md#the-options-the-best-value-per-second-wins));
- their income estimate above.

## Where their base is (`refine_enemy_home`, mod.rs:2556)

With labs of several players known it is **one player's** base, the one nearest ours (`near_base`), never the middle of all
theirs. Where each of their players walks out from is `their_homes`.

Called each slow pass (mod.rs:2290). The first rule that applies sets `enemy_home`:

1. **Their labs.** When any of their labs is remembered, it is the mean of the labs' positions. Not every building:
   extractors stand spread over the map (rs099).
2. **Their buildings in their start box.** With no lab, it is the costliest building of theirs we know of and those
   within their commander's build distance of it, weighed by cost (rs226).
   - Only buildings inside **their start box** (`their_box`, from the game setup) count. A Guard and extractors in the
     middle are their front, not their base (rs238: the base read 670 from ours while BARb stood in its corner).
   - Buildings outside the box count only once every start in it has been looked at empty.
3. **Their starts.** With nothing of theirs known to stand, it is one of `their_starts`
   ([start.md](start.md#their-start)) that no look has ruled out. A look rules out its sight radius plus their
   commander's build distance around where it stood.
   - Once any building of theirs has been seen (`their_built`: every one, kept after it dies, in or out of their box),
     it is the start left whose metal-weighted distance to those buildings is least. Their builders walk out from
     their start (gate08: four extractors seen at x 4224-6175 and killed; the fallback without them sent the army to
     (7496,5872) for six minutes, with them it reads (6771,1378), 710 from BARb at (6899,684)).
   - With none seen, the likeliest start by the start reasoning.
   - Weighed again only when a building is seen or a look is taken (`their_pick`).
4. With none of these, it stays where it was. At first that is the centre of their start box, or without boxes the map
   centre.

Every distance-based decision reads `enemy_home`: meet times, raid clocks, the midline that marks "their side", and
attack targets at an unseen commander.

## Their units in groups (army.rs:3098)

Each army tick, the army reads their armed units (and their commander) as a player reads them: in groups, not one by
one. The grouping rules:
- Units of one kind join a group when they are within one weapon range of the group's first member, and their
  uncertainty is within that range of its uncertainty.
- The group stands at its members' centre, with the disc that holds where every member may be (`Group`, army.rs:5663).

The army's guards walk the groups, not every unit. rs259: walked unit by unit with 182 of theirs remembered, the army took
331 of 364 s a minute and the game ran at a sixth of its speed. See [army.md](army.md).

**Citations:** rs069, rs080, rs082, rs086, rs099, rs106, rs116, rs132, rs133, rs135, rs136, rs154, rs157, rs171,
rs188, rs194, rs226, rs238, rs259, rs260, rs270, rs271; owner 2026-12-01.

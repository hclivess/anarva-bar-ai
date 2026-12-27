# The raid model

[Back to the tree](index.md)

This page covers how a player reads the risk at a spot: when their raiders can first be there, with what, and whether
what we have there in time wins. Every reader of a spot's risk uses the same functions, so they agree (rs168). The
readers are the extractor job, energy, a tower, a lab frame, the builder going there and the lab's constructors. All of
it is in econ.rs.

```mermaid
flowchart TD
  Clock["their_first: their lab and first fighter on the clock"] --> Hold["spot_hold: held, raider speed, ready"]
  Seen["enemies in sight, radar, killed kinds"] --> Hold
  Seen --> By["raid_by: what can stand at a point by t"]
  Hold --> First["raid_first: when the first raid can be there"]
  Reach["foe_reach: a known fighter near"] --> First
  First --> By
  By --> Unseen["the unseen: their lab's turns, a build of its own then a fighter"]
  Unseen --> Force["the raid and its health"]
  Force --> Held["spot_held or lab_held: our share of the fight there"]
  Ours["fighters_in_time, the builder, first_guard"] --> Held
  Stand["raider_stand: where the raider fires from"] --> Towers["our towers that reach that point"]
  Towers --> Held
  Guard["a tower we would put beside it"] --> Held
  Held --> Retake["retake: when the army wins it back"]
  Retake --> Kept["kept income: as long as ours stand (mex_life), capped by spot_life"]
  Kept --> Jobs["extractor, tower and lab values"]
  Force --> Log["ANV-RAID every 30 s"]
  click Seen "#sight"
  click Jobs "#builders"
  click Towers "#towers"
  click Log "#logs"
```

## The clock of their first fighter

- **`their_first`** (est/raid.rs:179) gives the seconds into the game when their first ground fighter can be out. It is
  the later of two clocks:
  - **`their_first_physical`** (est/raid.rs:233) is the soonest the game allows. For each lab their commander can build,
    it takes the later of two times: the lab's build time, and the time their commander's make needs to pay the lab's
    energy beyond the starting store. It adds their quickest ground fighter from that lab (`their_unit_secs`,
    est/raid.rs:211), and the quickest lab wins. Our commander stands in while theirs is unknown.
    - rs168: build time alone read 0:24, and every spot was raided from 1:00 on.
    - rs167-rs169: BARb's lab stood at 1:04-1:20, its first fighter at 1:20-1:28.
  - **The mirror** is when our own best order puts our first lab up (`plan_lab`), plus their quickest fighter's build
    time. `plan_lab` is set by the [order search](order-search.md#step-2-the-order-econrs5770-5836) while we have no
    lab, and kept once our first was begun, also after it is lost (`clock_moves`). They face the same choice, so their lab stands no sooner than our best order puts
    ours.
    - rs170: `ready=25`, every spot raided from 0:25, four Sentries before the lab at 4:05; BARb's lab stood at 1:14.
  - **Before our first plan** there is no mirror, and no raid is counted (`ready=inf`). The first plan is drawn with
    nothing of theirs able to come, and the lab it puts up is the clock from then on. A plan with no lab in it puts
    their lab no sooner than the plan's end.
    - gate11: the physical floor stood in at 0:00 (`ready=25`). Every spot read as raided, and the first plan put the
      lab first at 0:31. That lab became their clock, so their first fighter was forecast at the middle by 0:50,
      against 1:30 in truth (`raid_check gate11`). We stayed on 3 extractors from 2:00 to 4:00.
    - In memory from gate11's tape (op00 the old clock, op01 this one), metal income at 2:00/3:00/4:00 went from
      4.3/11.2/13.5 to 8.9/13.5/18.1. The same-map winners had 8.9/13.5/15.8.
- **`spot_hold`** (est/hold.rs:357) returns three values:
  - `held`: our share of the fight. It sets our army members plus our commander (`home_mix`), against `enemy_mix`,
    against the enemy force.
  - `raider`: the speed of their fastest ground fighter.
  - `ready`: the seconds before they can field one. It is **0 once any armed mobile non-builder of theirs has been
    seen**, else the first-fighter clock.

## What can stand at a point (`raid_by`, est/raid.rs:276)

`raid_by` gives the raid that can stand at `at` within `t` seconds, as a list of (def, count). It has four parts.

**1. The known fighters.** Every armed ground unit of theirs we know of counts (a non-builder, or their commander). It
is placed by its walk into reach from where it was last seen, less the ground it may have covered since
(`uncertainty`).

**2. Their commander, while never seen.** It walks its build route (`their_com_route`, start.rs:1324), computed once per
`enemy_home` and kept in `their_route`:
- While it is still on the route, it counts at a point only if that point is in its reach from its current place or its
  next place.
- Once the route is done, it walks freely from its last place.
- rs167: their commander was on our half from 3:00 and killed our second Bot Lab at 5:09.
- rs224: walking straight from home, it read at the pond by 0:30, every Tidal there read lost, and our start was wasted.

**3. The unseen.** This is what their labs have made and we have not seen. It is made as the kinds of fighter we have
seen, counted by number, those we killed included (`killed_kinds`; rs171). While none has been seen, it is their
fastest ground fighter (rs167: as the fastest always, the count was three times too high).

The metal made by the time it must leave their base to be at `at` is
`unit_m + max(left x rate_m, (left - one) x blind_rate)`, where:
- `left = now + t - walk - first`. It is 0 before the first fighter is out (rs170).
  - A `left` within one engine frame of 0 counts the first fighter. `raid_first` sets `t` to the walk after `first`, so
    `left` is 0 except for rounding. Read strictly, its sign decided whether the lab saw any raid: in memory on v1a06's
    tape the lab read `raid=0` from f=2610 to f=3750 and made two Construction Bots before its first Pawn at 145 s
    (winners 85-110 s). Counted, the first armed unit comes at 87 s (v1a07's tape).
- `rate_m` is the rate they have shown: the fighter metal seen and killed, over the time since their first fighter could
  be out.
- `blind_rate` is the most the lab can make, `unit_m / one` capped by our metal income (the horizon's premise), divided
  by **the lab's two turns**. A lab takes turns: a build of its own choice (a constructor, as ours makes), then a
  fighter, with its time and metal shared between the two.
  - rs263: with the shown rate alone, one Rascal stood for the whole raid until a unit was seen.
  - rs263 decide f=1800: the full rate read 243 by 2:00 and 446 by 3:00, against BARb's 120 and 240.
- From that total it subtracts the fighters known and those killed. The rest is spread over the mix of kinds.

**4. Feedback.** Every 30 s the slow pass logs `[ANV-RAID] f= ready= mid=x,z their_home=x,z n/metal +0:n/m +30:...
+60:... +120:...` (mod.rs:2417). It reads the midpoint between the two bases, with `c` when their commander can be
there. `tools/raid_check.py` sets it against the fighters that really stood on our half (owner, 2026-12-01).

## Who holds a spot

### `spot_held` (est/hold.rs:195)

`spot_held` is the share of a raid on an extractor (or a frame) that we win. It is computed in these steps:

1. **What we meet.** `them` is the raid, plus what of theirs is there already (`defenders(at, 0)`: their towers that
   cover it, and their commander from their start).
2. **How long the building lasts.** `t_kill` is the building's health divided by their dps on it. A frame's health
   rises with its build progress, so it dies only once their dps outruns that growth (rs139).
   **The warning comes on top** (`warning`, est/raid.rs). Our fighters move once the raid shows, not at its first shot.
   The warning is the radius around the site our sight or radar surely covers (each eye's radius less its distance, and
   a standing building's own sight; a frame has none), less the raid's reach, at its fastest raider's speed. Counted
   only from the first shot, every place away from the army read as lost (sim self70 4:00: a Construction Turret by our
   lab `place=0.00` with no raid within 950 until 8:00; self71: 13 extractors before 10:00 priced 0.04, and 3 buildings
   lost all game). `lab_held` adds it the same way, with the lab's own sight.
3. **Our side.** These are added together:
   - our fighters that reach it within `t_kill` (`fighters_in_time`, est/raid.rs:989). The commander counts only against
     raiders that cannot open its reach while it walks there (`holds_spot`, rs263).
   - the frame's own armed builder, when it is not already counted, since it stands at the site while it builds (rs258).
   - a **tower we would put up beside it** (`guard`): whatever reaches the spot is in its reach.
   - **our towers that reach the raider's firing point.** This is `raider_stand` (est/raid.rs:57) at the raid's longest
     ground reach (`raid_reach`, est/raid.rs:70): the first point of its way in that is within its reach of the target,
     or, with no way known, the target moved by its reach toward their base. A tower that only reaches the spot itself
     does not guard it (rs237: Sentries 321 and 400 behind the middle extractor; Gators killed it from the west 6
     times).
4. **The share.** `share(ours, raid_strength(them))`. `raid_strength` (est/raid.rs:945) is their force against our mix,
   kept per frame in `en_cache`. The army's share against their whole army is not used here (rs066, rs069).

### `lab_held` (est/hold.rs:293)

`lab_held` is the same for a standing lab, with these differences:
- the commander counts from home, where it works once the lab stands;
- while we have no fighter of our own, it counts the guards our lab will have made by then (`guards_by`,
  econ.rs:1987, built on `first_guard`, econ.rs:1849; rs170);
- towers count only when they reach the raider's firing point, as above.

### `retake` (est/hold.rs:143)

`retake` gives two things: the seconds until the last of our fighters that hold the spot is there, and the share they
win against the raid plus what of theirs holds the place by then (`defenders`). The extractor job asks it twice: once
for how long until we are back, and once against the raid as it will have grown by then (`raid_by` at
`arrive + back`). Both are kept in `back_cache` (est/hold.rs:84).

## An extractor with a tower beside it

The extractor job (est/hold.rs:96) also weighs the pair: the extractor plus each armed building the builder can make.
Each pair is valued the same way:
- the extractor is held at its own share until the tower stands, and at `spot_held` with that tower as `guard` after;
- the cost is the tower's value plus the part of it the raid kills;
- the best pair that adds value is kept.

Why: valued alone, the spot read lost and a tower guarded nothing until it stood, so neither went up. rs262 held one
extractor for 20 of 29 minutes (`held=0.00 won=0.11-0.18`), while the Hooked winner 1415ee6a put Sentries by its
extractors within 20 s (3:50 extractor, 4:10 and 4:28 Sentries).

## A spot's measured life (`spot_life`, `spot_odds`, econ.rs:4161, 5062)

The raid model counts one raid, with the army winning the spot back for the rest of the game. The game shows the raid
coming back (rs180: one spot begun 3 times and lost each time). `spot_life` handles this with the extractor deaths at
the spot (within its footprint): the time since the first of them, divided by how many died. It is None while none has
died. `spot_odds` then gives, under that mean life, two values:
- the seconds an extractor stands once up, counting that its frame must first live through its build (rs181);
- the share of a builder standing there that meets the next raid.

`kept` is capped by the first.

### The chance a raid comes while we build (`raid_comes`, econ.rs)

`1 - e^(-(travel + build - reach) / mex_life)`: `reach` the seconds until a raider could be at the spot, `mex_life` how long an
extractor of ours stands per loss in this game. Their tower or defender at the spot counts as there (`exposure`). It is the
share of frames met (`frame_deal`) and of the builder's risk, for the builder and for the lab that would make one.
Measured on v1a96-108: 83% of extractors built at under 15 s open to a raid, 72%, 68%, 58% (60-120 s), 8% beyond, whatever
the frame forecast said; before, a raider that could come was read as there.

### A spot we don't hold (`unheld_secs`, `mex_life`, econ.rs)

Once a raider could be there, the part of the time we don't hold a spot is not lost at once. An extractor there is
reckoned to stand `mex_life` seconds in the mean: the seconds all our extractors have stood this game over how many we
lost, with one loss at the least. Until an extractor has fallen, all our other buildings count too, stood and lost
(`mex_stands`): extractors alone read 0 s with none built, and the first was never worth building (v1a180). If winning the spot back brings more, that counts instead. Under their tower, or with
their defenders there, nothing stands. The spot's own record (`spot_life`) still caps it. Read by a builder's extractor job
(`mex.rs`) and by a new constructor's worth (`cv.spot`).

Before c76bb1e the spot read as taken the second a raider could be there, and four teams finished no extractor from 1:29 to
5:02 (v1a107). Over v1a96-107 one was lost per 1,889 s stood to 5:00, 947 s at 5-10 minutes, 626 s at 10-15.

## Towers: what lies behind a site (`raid_paths`, `raid_ways`)

- **`raid_paths`** (est/raid.rs:635) is the engine path of their raider from `enemy_home` to each finished unarmed
  building of ours, using the path type of one raider kind: the kind already walked while it can still raid, else the
  walked kind with the most metal, else the kind with the most metal (vs100: picking the first in the list changed kind
  21 times and walked 10 new kinds, 47 and 37 walks in one frame at 27:15-28:12, 80 ms; kept, it changed once). The cost:
  the paths are one kind's while a raid holds up to 12.
- **`raid_ways`** (est/raid.rs:571) gives one `RaidWay` (econ.rs:8160) per building, for a raid reach: where the raider
  stands to fire on it, the stretch of path walked up to that point, and the box around both.
  - `RaidWay::behind(at, range)` (est/raid.rs:674) says a tower at `at` stands in the way: its reach covers the stand or
    the walk. The box is tested first.
  - The [tower job](towers.md) counts only the buildings behind its site.

**Caches.** The tower job's cached results are kept until the ground changes:
- `raid_path_cache` is keyed by path type and `enemy_home`.
- `raid_way_cache` is keyed by raid reach.
- `behind_cache` is keyed by site, tower reach and raid reach.

`forget_ground` (mod.rs) clears the last two when a building of either side goes up or comes down. A kept raid path is
not thrown away: it is marked to walk again only over the stretch the building can change (`cut`: from the first to past
the last segment it touches), and `raid_paths` walks that stretch alone and splices it in. A building put up only
lengthens walks, so only segments crossing its body plus the raider's reach are cut (`path_first_cross`); one gone can
shorten only walks that pass near its ground (the ellipse bound: endpoints to its place and back no longer than the path
plus the reach, then `path_first_near`). Before, every path within the reach was truncated and walked again from the
cut: vs98 21:00, 517 walks, 258 ms on one frame. A building means a finished structure (`!def.mobile`), not
`Enemy.building` (a frame going up): their units killed as frames had read as freed ground (sim self141: 1,661 Instigator
and 461 Halberd cuts). In-memory self142: `raid_paths.miss` 498-903 calls a minute at 13:00-15:00 (0-1 ms), against
1,049-1,859 at 12:00-13:00 in self140.
A path not yet found (a new building, a raider kind or base let go) is the trunk (`raid_trunk`, their raider's walk from
`raid_from` to our base) up to its step nearest the building, then one walk from that step (`trunk_walk`): a shortest
walk's every head is the shortest to its end. Walked whole from their base, each was a walk across the map: 87 in one frame
when the way opened, 41-42 when new buildings were weighed (vs102 replayed, f=29881, 27511, 52411; `raid_paths.miss`
38-49 ms a frame). Each look that walks logs `[ANV-RPATH]` (new, detour, moved; the key before and after; kept; empty):
vs102 to 30:00, 1,337 new, 1,377 detours, 305 after a kind or base change. The tape can't answer the new walks (it holds
the live game's questions only), so the gate is re-recorded by the next real game.
The tail starts from the nearest trunk step that none of our standing buildings covers (grown by the raider's half
width): a step under one of ours is ground no walker stands on, and every tail from it came back empty (vs104 replayed
f=27736: all 91 paths empty, the tails from (1448,3724) and (1544,3724), inside our base). A building of ours gone
(`forget_ground`, noted in `raid_freed`) keeps the paths it cut but, while any path is empty, walks one empty building's
path again from the freed ground; a walk that reaches it lets the empty ones go to be walked afresh. `[ANV-RPATH]` counts
those walks in `gone=`. On vs104 the gate's frames over 33 ms went from 11 to 6 (none after 20:00).
A way round one of our buildings the engine finds none for is walked instead from the trunk to the detour's end, once
for every path through that gap: the step a detour starts from can stand on ground the engine blocks that our footprints
don't cover. If that comes back empty too, the path is *shut*: its course and gap are kept (`raid_shut`), and when a
building gone opens the way only the way round the gap is walked again. Emptied, all of them were walked again whole:
vs107 live, 18 looks of 46-108 walks in one frame (f=43861: 85 walks for one gap).
`on_finished`
clears the last two when one of ours is finished (rs265: `tower.behind_miss=1054/25710` ms a minute before).

The per-frame caches below are cleared each `period()`, and a miss is computed only while the frame budget allows
(`may_miss(LOOK)`, see [frame-budget.md](frame-budget.md)):
- `raid_first_memo` (est/raid.rs:546);
- `spot_held_memo` (est/hold.rs:17, with no frame and no builder; rs266: `mex.held=14036/11981` ms a game minute for 65
  constructors).

## When a known raider comes to a spot (`raid_turn`, econ.rs)

`raid_turn` gives the seconds until one of their raiders is at a point. Every raider is followed on a tour of our
buildings, the nearest first, each stop timed at when the building there is dead (`raid_tour`).

- Raiders in sight set out now from where they stand.
- Raiders out of sight (`foes_gone`) set out where and when they were last seen, until the tour could have crossed the
  map.
- **A tour is dropped once what it said is disproved** (`tour_failed`): it has a building of ours dead by now, that
  building stood when the raider was last seen, and it still stands. Pawns and Blitzes lost from sight were reckoned six
  to eight buildings deep in our base while nothing of ours fell for three minutes, and every free extractor spot read
  `frame=0.00 kept=0`: no extractor from 7:27 to 12:46 (v1a88, lost at 17:37).
- A tour whose stops are all still ahead counts, and so does one past a building put up after the raider left.
- Tests: `tour_tests` in econ.rs.

## Our raids: what stands there

- **Which spots they hold** is one forecast, `their_claims` (`est/claims.rs`): their constructors claim outwards from every
  start and lab of theirs we know, as fast as their income pays for it. The raid's worth to a lab, the raiding party, the
  army's raid and the scouts read the ones nobody has seen through `Brain::unseen_mexes`.
- **Three faults known and not fixed.** Each was fixed so that its number came true, and each fix lost practice games
  (Cortex, 8 seeds or the first 4, against 7 of 8 without them), so the code is out and the faults stay open:
  - *A guess is taken as certain.* 1.3 to 2.8 times as many guessed extractors are counted as stand. With odds by their
    order: 1.0x, and 6 of 8 won together with the next one.
  - *A killed one is reckoned back in 26-39 s*, their builder's walk and build time. In truth it stays gone 140-170 s. Read
    from the game's record: 0.92x, and 4 of 8 won.
  - *The book of ended parties* misses the parties that died and most of the kills. Corrected: every party booked, worth
    taken told 0.09, true 0.12 (was 0.02 against 0.19), and 2 of the first 4 won: it sent about half as many parties.
- What they have in common: they change how much a raid is thought worth while the raids themselves take little. A party of
  one or two is sent past foes and dies on the way, and its loss is told too low. That comes first; the three come back
  on top of it.
- Closed by `tools/gone_close.py` (time gone, and parties sent where one stood) and `tools/claim_close.py`.

## Other readers

| Function | Line | Returns |
|---|---|---|
| `raid_first(at, ready, raider)` | est/raid.rs:475 | the first raid at `at`: when it can be there and the `raid_by` force then, with its hp. The time is their raider's walk from their base after `ready`, or sooner from a known fighter (`foe_reach`). |
| `raid_then(at, t)` | est/raid.rs:624 | the `raid_by` force at `at` at `t`, with hp |
| `defenders(at, t)` | est/raid.rs:105 | what of theirs fights for a place besides the raid: towers covering it, armed units on their side in time, their commander from its last place or start, their unseen army from their base (rs110, rs112) |
| `tower_covers(p, u)` | est/raid.rs:78 | whether a tower of theirs reaches `p`, to the building's edge (rs141) |
| `at_stake(b)` | econ.rs:1178 | what losing this builder costs: its priced value; for the commander under deathmode com, everything we own plus our income over the horizon, at the jobs' prices (rs073, rs244, rs247) |
| `com_hold()` / `com_risk(...)` | econ.rs:1209 / 1793 | the commander's cover and the risk of a job: caught at the site or alone on the way (rs204, rs243, rs247); see [commander.md](commander.md) |
| `foe_reach(p)` | econ.rs:1628 | seconds before a known enemy fighter in sight or on radar can have `p` in reach (rs073, rs076) |
| `first_guard(at)` / `guards_by(at, by)` | econ.rs:1849 / 2100 | while we have no fighter: our lab's quickest ground fighter, when it can stand at `at`, and how many by `by`, within the horizon (rs169, rs170) |

The midpoint between `home` and `enemy_home` is taken as the edge of our half here and in the army
([open-gaps.md](open-gaps.md)).

**Citations:** rs066, rs069, rs070, rs073, rs076, rs110, rs112, rs139, rs141, rs167-rs171, rs180, rs181, rs204, rs224,
rs237, rs243, rs244, rs247, rs258, rs262, rs263, rs265, rs266; Hooked winner 1415ee6a; owner 2026-12-01.

### How our parties end (measured 2026-12-23, not fixed)

258 parties of 16 games in memory (n60 and n62, Armada and Cortex, seeds 0-3), by how they ended:

| end | parties | worth weighed | worth taken | loss told | loss true |
|---|---|---|---|---|---|
| beaten where it stands | 96 | 144,469 | 7,839 | 9,427 | 7,295 |
| the party is dead | 49 | 56,459 | 2,239 | 2,699 | 9,725 |
| the spot is empty | 81 | 32,313 | 15,397 | 1,404 | 94 |
| the target is gone | 32 | 22,881 | 20,939 | 1,131 | 626 |

- **More than half of the worth is given up by parties called off**, and 65 of those 96 had lost nothing. The check that
  ends them asks only whether they beat what reaches them this tick; the walk round it, or another extractor, is not
  weighed, and the party goes back to the army.
- **Some of what calls them off isn't there.** Of 59 such ends (n57 and n62), the foe that weighed most was truly more than
  900 away in 20, and 15 of those parties were whole.
- **A party that dies was told 0.28x of its loss**; over all parties the loss told is 0.83x of the true one. So a blanket
  raise of the loss would be wrong: it is too low for the walks that meet someone and too high for those that don't.

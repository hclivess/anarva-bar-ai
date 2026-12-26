# Start position

[Back to the tree](index.md)

## Our start: `choose_start` (start.rs:9)

**Chooses:** one point in our start box.
**When:** once, at init (engine.rs:60), after `Brain::new` ([init.md](init.md)). The point is sent with `send_start`
(engine.rs:61); `[ANV-START] sent (x,z) r=`.
**Only when** the start type is 2 (chosen in game). With a fixed or random start, or with no box, or no commander
def, the engine's position is used as is (a fallback, see [open-gaps.md](open-gaps.md)).
**Their side** is timed from their reasoned start (`enemy_home`, when it lies in their box), not from every point of
their box at once (rs131: the fastest box point per spot had them on our back corner spot at 1:21).

**Options** (`start_values_why`, start.rs:188, under `best_start` start.rs:107 and `start_values` start.rs:168): every
point of the box on a grid of the commander's build distance (start.rs:238-248, starting half a step in), plus every
metal spot inside the box. Each candidate is valued once and the list is sorted best first: the pick, the list and the
log lines each valued all 476 candidates again on Comet Catcher Remake (rs264 decide: `start_all=72286/4285`, a minute
before frame 0).

**Horizon** (start.rs:236): before the game the commander is all we own, so
`H = commander value / commander metal make + map diagonal / their commander's speed`.

### Places (`places`, start.rs:1151)

What a commander builds on the way, each an item `(position, metal-equivalent a second, build time, value)`:

- every metal spot: `spot metal x extracts` of the commander's extractor;
- every tidal stand found at init ([init.md](init.md)): one generator each, its energy rate (`e_rates`) / `e_per_m`.
  rs219, rs220: the start weighed spots alone and started 1000 from Hooked's pond; the winners who start on this side
  stand at the pocket's mouth and walk to the pond (f2b2c4.. thompha (2458,1473): Tidal at (1560,1032) 0:27, lab beside
  it 0:38; 1415ee.. TM_SlickLikeVik (2461,1357): Tidal 0:46, 1:12).

**Rate** (the discount): the best payback the commander can repeat, the best land energy producer it builds
(`energy rate / e_per_m / its value`; tidal generators left out, they stand only in the water there is, a place like a
spot). Without one, an extractor's rate on the mean spot. rs223: discounted at the Tidal's own payback, a Tidal was worth
nothing and no candidate's route took the pond. rs102: undiscounted, the best start was the middle of all spots, 409-500
from its first three extractors.

```
worth(t) = (e^(-rate t) - e^(-rate H)) / rate
net(i,t) = yield_i x worth(t) - cost_i x e^(-rate t)      (an item built at t, its cost paid then)
```

### Their clock per place (`their_times`, start.rs:729)

When their side holds each place, reckoned once for all our candidates (rs264 decide: `start_their=14175/1905` of
27090 ms when reckoned per candidate):

- **their start reasoned:** their commander's own route from it (`com_route`, start.rs:1244: greedy, next the place with
  the most `net / (walk + build)` while it pays), or their first constructor (`first_con_of`, start.rs:1371: the fastest
  lab and constructor pair, plus walk and build), whichever is first. rs222: timed straight from their start to each
  place on its own, their commander stood at every place at once and our corner start won;
- **not reasoned yet** (while reasoning it): the fastest point of their box (grid of their build distance, start.rs:1354)
  for each place, walk + build. rs130, rs131: the nearest box point can be behind a cliff on Hooked.

Walks are along the engine's path (`walk_s`, start.rs:831), to build reach.

### Value of a start `c` (`value_why`, start.rs:330)

1. **Left places.** A place the commander does not take goes to our first constructor if it gets there before their
   clock and before H (`+net`, `con(x,z)@t`), else to them if they get there within H (`-net`, `them(x,z)@t`): in a game
   of two, what they hold counts against us as much as what we hold counts for us.
2. **The commander's route**, planned whole as a player plans the first minute. `can` = the places it reaches first
   before their clock and H. Starting from an empty route and from each place of `can` as the first step, the route is
   improved by moves (put a place in at any step, take one out, move one to another step, put one in another's stead),
   the best move each round while one adds; each step must finish before their clock and H and add over leaving the
   place (`net - left`). The best route over all starts is kept. rs221: one greedy step at a time the corner came first
   and the pond and the middle were theirs; rs259: from an empty route alone the moves stopped with the middle and the
   pond in the wrong order (4278 against 4379); rs264: every order weighed held the start screen a minute
   (`[ANV-START] sent` at 1:34, the engine's hang detection twice).
3. **Total** = sum of the left places + the best route's gain.
4. **Less the metal thrown before the first build.** The store starts full (1000 of 1000), so every second the
   commander walks to its first place throws its own make over the cap (`thrown`: the store now + make x the walk
   beyond its build reach, less the cap; before frame 0 the cap reads below what the store holds, so the cap is at
   least the store). gateR started 212 from its first spot against a reach of 169 and threw 2 metal by 1:00 (`spill`).

**Tie-break:** the first strictly greater value in candidate order (grid first, then spots; the sort is stable).
**Log:** `[ANV-START] box=(..)-(..) cands= H= best=(x,z) v= default=(x,z) v=`, then `[ANV-START] cand (x,z) v= rate=
con= places=n/can com(x,z)@t ... con(x,z)@t ... them(x,z)@t ...` per candidate (best first), `[ANV-START] path/straight
from best:`, and `[ANV-START] ms start_their= start_left= start_steps= start_route= start_all= path=` (where the start
reasoning's time went, ms/calls).

**Citations:** rs102, rs127, rs130, rs131, rs219-rs223, rs259, rs264; Hooked winners f2b2c46a (thompha), 1415ee6a
(TM_SlickLikeVik, corner extractor by a Construction Bot at 2:31); Comet Catcher winners 57d1df6a, ea25036b (two spots
built by 0:16); owner 2026-11-30 ("walking ... doesnt really produce anything").

## Their start

**Where:** `Brain::new` (mod.rs:1146-1195).
**Chooses:** the point in their box where we assume their commander stands before anything is seen.
**How:** a chain of best replies, each against one start of the other side (a start valued against every point of the
other box at once put each commander on every spot first, rs131):

1. their best start against ours anywhere in our box;
2. our best start against that one;
3. their best start against ours from step 2. This is `enemy_home` (any value above `f32::MIN`; a negative value still
   counts as a start, rs128).

`start_values` ranks every candidate in their box by the same value; that list is `their_starts`, the places the
scout looks while no lab of theirs is seen ([scouting.md](scouting.md)).

**In the game:** their commander, never seen, walks the route `their_com_route` (start.rs:1324) reads from `enemy_home`,
place to place, as the start reasoning reads it; the raid forecast puts it there (`their_route`, est/raid.rs:329-363;
rs224: from home straight at every site, it stood at the pond by 0:30 and every Tidal there read as lost)
([raid-model.md](raid-model.md)).

**Log:** `[ANV-THEIRSTART] likeliest: (x,z)=v ...` (the top 8 only) and
`[ANV-THEIRSTART] box centre (x,z) assumed start (x,z) v= cands=`.

**Citations:** rs095 (scout looked out from the box centre while BARb stood elsewhere; 12 looks saw nothing), rs128,
rs131, rs224.

How `enemy_home` changes during the game (`refine_enemy_home`, mod.rs:2556): [sight.md](sight.md).

```mermaid
flowchart TD
    Box["our start box, start type 2"] --> Cands["candidates: grid of build reach plus spots"]
    Init["their start from the best reply chain"] --> Their["their_times: their commander route or first constructor"]
    Places["places: spots and tidal stands"] --> Their
    Places --> Rate["rate: best repeatable land energy payback"]
    Rate --> Net["net of a place built at t"]
    Cands --> Left["left places: our constructor first or theirs"]
    Their --> Left
    Net --> Left
    Left --> Route["commander route by moves from every first place"]
    Their --> Route
    Route --> Total["value = left places + route gain"]
    Total --> Best["best candidate"]
    Best --> Send["send_start engine.rs:61"]
    Best --> Log["log ANV-START box, cand, ms"]
    Send --> Game["game: their_com_route feeds the raid forecast"]
    click Init "#init"
    click Game "#raid-model"
```

## Beside allies

A place counts for our start from when we take it until anyone else would, their side or an ally whose start we have seen
(`first_else`). Counted until their side alone, starting beside an ally paid (v1a160: 391 apart, half the box empty).

# Start position

[Back to the tree](index.md)

## Our start: `choose_start` (start.rs:9)

**Chooses:** one point in our start box.
**When:** once, at init (engine.rs:35), after `Brain::new`. The point is sent with `send_start`; `[ANV-START] sent (x,z) r=`.
**Only when** the start type is 2 (chosen in game). With a fixed or random start, or with no box, or no commander
def, the engine's position is used as is (a fallback, see [open-gaps.md](open-gaps.md)).

**Options** (`best_start`, start.rs:84): every point of the box on a grid of the commander's build distance (step
`build_distance`, starting half a step in), plus every metal spot inside the box.

**Horizon** (start.rs:95): before the game the commander is all we own, so
`H = commander value / commander metal make + map diagonal / their commander's speed`.

**Value** of a start `c` (`value_why`, start.rs:171), in metal over H:

1. **Time value of metal.** Metal earned at `t` is worth `(e^(-r t) - e^(-r H)) / r`, where `r` is the best payback rate
   the commander can repeat: the best energy building it can build (that can stand on this map: a Tidal Generator
   only where tidal sites exist), energy rate / `e_per_m` / its value. Without one, an extractor's rate on the mean
   spot. (rs102: undiscounted, the best start was the middle of all spots, 409-500 from its first three extractors.)
2. **Their clock per spot.** For each spot, the time their commander walks there (engine path, not straight line) and
   builds an extractor: from their reasoned start if we have one, else from the fastest point of their box.
   (rs130, rs131: the nearest box point can be behind a cliff on Hooked.)
3. **Our commander's route.** From `c`, repeatedly take the spot with the most `metal x worth(clock + step) / step`
   (`step` = path walk to build reach + build time). A spot we would finish after their clock or after H is left out.
   Each taken spot adds `metal x extracts x worth(clock)`.
4. **The first constructor** takes left-over spots: its time is the fastest lab build plus constructor build (among the
   commander's labs and their mex-building mobile builders) plus walk plus build. A spot it reaches before them adds
   its worth; a spot they reach first, within H, subtracts its worth (what they hold counts against us).

**Tie-break:** the first strictly greater value in candidate order (grid first, then spots).
**Log:** `[ANV-START] box=(..)-(..) cands= H= best=(x,z) v= default=(x,z) v=`, then `[ANV-START] cand (x,z) v= <steps>`
per candidate (the steps read `com(x,z)@t`, `con(x,z)@t`, `them(x,z)@t`, `rate=`, `con=`), and
`[ANV-START] path/straight from best:`.

**Citations:** rs102, rs127, rs130, rs131; Hooked winners f2b2c46a (thompha), 1415ee6a (TM_SlickLikeVik corner extractor
by a Construction Bot at 2:31); Comet Catcher winners 57d1df6a, ea25036b (two spots built by 0:16); owner 2026-11-30
("walking ... doesnt really produce anything").

## Their start

**Where:** `Brain::new` (mod.rs ~474-505).
**Chooses:** the point in their box where we assume their commander stands before anything is seen.
**How:** a chain of best replies, each against one start of the other side (a start valued against every point of the
other box at once put each commander on every spot first, rs131):

1. their best start against ours anywhere in our box;
2. our best start against that one;
3. their best start against ours from step 2. This is `enemy_home`.

`start_values` ranks every candidate in their box by the same value; that list is `their_starts`, the places the
scout looks while no lab of theirs is seen ([scouting.md](scouting.md)). A negative value still counts as a start
(rs128).

**Log:** `[ANV-THEIRSTART] likeliest: (x,z)=v ...` (the top 8 only) and
`[ANV-THEIRSTART] box centre (x,z) assumed start (x,z) v= cands=`.

**Citations:** rs095 (scout looked out from the box centre while BARb stood elsewhere; 12 looks saw nothing), rs128, rs131.

How `enemy_home` changes during the game: [sight.md](sight.md#where-their-base-is-refine_enemy_home-modrs990).

# The raid model

[Back to the tree](index.md)

How a player reads the risk at a spot: when can their raiders first be there, with what, and will what we have there in
time win. Every reader of a spot's risk (extractor job, energy, tower, lab frame, the builder going there, the lab's
constructors) uses the same functions so they agree (rs168). All in econ.rs.

## The clock of their first fighter

- **`their_first`** (econ.rs:767): seconds into the game when their first ground fighter can be out. The later of:
  - `their_first_physical` (econ.rs:789): the soonest the game allows: for each lab their commander can build, the later
    of its build time and the time their commander's make pays its energy beyond the starting store, plus their quickest
    ground fighter from it (`their_unit_secs`, econ.rs:772); the quickest lab wins. Our commander stands in when theirs is
    unknown. rs168 (build time alone read 0:24, every spot raided from 1:00 on); rs167-rs169 (BARb's lab at 1:04-1:20,
    first fighter at 1:20-1:28).
  - the mirror: when our own best order puts our first lab up (`plan_lab`, set by the
    [order search](order-search.md#step-2-the-subset-search-bitmask-dp) while we have no lab, kept once ours stands), plus
    their quickest fighter's build time. They face the same choice, so their lab stands no sooner than our best order puts
    ours (rs170: `ready=25`, every spot raided from 0:25, four Sentries before the lab at 4:05; BARb's lab at 1:14).
- **`spot_hold`** (econ.rs:1273) returns:
  - `held`: our share of the fight (army members plus our commander, against `enemy_mix`) against the enemy force;
  - `raider`: the speed of their fastest tier-1 ground fighter;
  - `ready`: seconds before they can field one. **0 once any armed mobile non-builder of theirs has been seen**, else
    the first-fighter clock.

## What can stand at a point (`raid_by`, econ.rs:830)

The raid that can stand at `at` within `t` seconds, as (def, count):

- every armed ground unit of theirs we know of, by its walk from where it was last seen, less the ground it may have
  covered since;
- their commander, from their start while never seen (rs167: their commander on our half from 3:00 killed our second
  Bot Lab at 5:09);
- what their labs have made that we have not seen, on the game clock: from `first`, fighter metal at the lab's build
  power and their metal (theirs taken as ours while unseen), less the fighters known and those killed;
- made as the kinds we have seen them make, the fastest kind while none is seen (rs167: as the fastest always, the count
  was three times too high).

**Feedback:** every 30 s, `[ANV-RAID] f= ready= mid=x,z n/metal +0:n/m +30:... +60:... +120:...` (mod.rs:956), at the
midpoint between the two bases, with `c` when their commander can be there. `tools/raid_check.py` sets it against the
fighters that really stood on our half (owner, 2026-12-01).

## Derived readers

| Function | Line | Returns |
|---|---|---|
| `raid_first(at, ready, raider)` | 942 | the first raid at `at`: when it can be there (their raider's walk from their base after `ready`, or sooner from a unit standing near) and the `raid_by` force then, with its hp |
| `raid_then(at, t)` | 948 | the `raid_by` force at `at` at `t`, with hp |
| `raid_paths` | 959 | the engine path of their raider from their base to each of our buildings |
| `fighters_in_time(at, t, them)` | 990 | our ground fighters and commander that reach `at` within `t`, as a force |
| `retake(at, raid, whole)` | 1012 | seconds until the last of our fighters is there, and the share they win |
| `spot_held(...)` | 1056 | share of a raid on an extractor we win: our fighters there before the raid kills it, plus towers covering it (rs066: the army's share given to every spot alike, 50 extractors lost far from the army) |
| `lab_held(...)` | 1116 | the same for a standing lab: fighters, the commander from home, our first fighter (first_guard), towers |
| `at_stake(b)` | 1154 | what losing this builder costs: its value; for the commander under deathmode com, everything we own plus our income over H (rs073) |
| `foe_reach(p)` | 1178 | seconds before a known enemy fighter can have `p` in reach (rs073) |
| `first_guard(at)` / `guards_by(at, by)` | 1211 / 1262 | while we have no fighter: our lab's quickest ground fighter, when it can stand at `at`, and how many by `by` (rs170) |

The midpoint between `home` and `enemy_home` is taken as the edge of our half here and in the army ([open-gaps.md](open-gaps.md)).

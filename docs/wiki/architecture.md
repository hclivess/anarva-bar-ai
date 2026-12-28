# Architecture: how the brain is put together

The brain (`core-rs/src/brain/`) is built in four layers. A layer reads only from the layers under it, so one part can
be replaced without reading the rest: a new estimator is one file, a new job kind is one function on a list, and the
frame budget is one place.

```
  4  Scheduler    brain/budget.rs        what runs this frame: the frame's share of looks, a pick cut and taken up again
  3  Decisions    brain/jobs/, army.rs   options -> value -> pick, one module a decision, inputs logged
  2  Estimators   brain/est/             what a spot holds, a raid, a walk, a force: valuations over the facts
  1  Facts        brain/memo.rs          what the engine said, kept with a named reason to ask again
     ----------   game.rs, tape.rs       the engine boundary: every question and every order, recorded and replayed
```

## Layer 1: facts (`brain/memo.rs`)

Every kept answer is a `Memo<K, V>`. A memo is declared with its name and the one reason it forgets:

| `Forget` | the answer can change when | examples |
|---|---|---|
| `Never` | it can't: defs, the ground, a spot's place, a field to a spot | `coarse`, `places_kept` |
| `Update` | the engine's slow update turns (`Brain::memo_period`; held while a pick is cut, so the pick weighs one game) | `raid_first_cache`, `back_cache` |
| `News` | a pick's news, claims included (`Brain::news`) | `cv_cache`, `cvs_cache` (a lab's constructor kinds and their streams: `lab.out` asked them per kind, 13,272 lookups for 3,459 streams, v1a04 32:00) |
| `SpotNews` | a spot news but a claim: an armed building of theirs or a dot of unknown kind seen or killed (`World::armed_gen`), a building of ours done or lost, the economy's class (a claim takes one spot out of the open spots and moves no other spot's worth) | `held_cache`, `mex_facts`, `spot_hold_cache`, `cv_spot_cache` |
| `Frame` | the frame turns | `site_cache` |
| `Stamp` | a stamp the owner gives changes (an income, a count of landed units) | `dps_cache` |
| `Unused` | nothing asked for it during the last update: kept while in use, so the store is bounded by what is in use, not by the game's length (`turn_keeping` names entries that stay, a field to a spot) | `path_cache`, `walk_routes`, `coarse_fields` |

A memo knows its size, so `[ANV-TIME]` can log what each one holds, and "nothing grows with the game" can be checked.
The rule "a fact is asked again only for a named reason" (CLAUDE.md §3) is then part of the memo's declaration, not
something a review has to catch.

## Layer 2: estimators (`brain/est/`)

These are pure valuations over the facts. They don't order units, don't touch the budget, and read the game only
through `&Game` questions that a memo keeps.

| file | what it estimates |
|---|---|
| `est/hold.rs` | what a spot or a lab holds against the raids that can come: `spot_held`, `lab_held`, `mex_facts_at`, `spot_hold`, `retake` |
| `est/raid.rs` | who can raid where and when: `raid_by`, `raid_first`, `raid_paths`, `defenders`, `fighters_in_time`, `theirs_unseen` |
| `est/walk.rs` | how long a walk takes, and its course: `travel_secs`, `path_len`, `walk_route`, `army_route`; how near a building a walk or a site answer runs (`pt_half`, `site_half`, `ground_seen`). The fields they walk are the ground model's (`ground.rs`) |
| `army.rs` (force) | the square-law force of both sides: `enemy_ctx`, `force_value` |
| `sim.rs` | the economy played forward (already its own model, checked by `sim_check`) |

## Layer 3: decisions

A decision lists its options, values each one on one scale (metal-equivalent over the horizon, minus risk; see
[valuation.md](valuation.md)), takes the best, and logs its inputs. The builder's job list is the largest:
`Brain::jobs` lists the jobs of each kind through `JOB_KINDS`, one function a kind, in `brain/jobs/`:

| kind | file |
|---|---|
| extractor | `jobs/mex.rs` |
| tower | `jobs/tower.rs` |
| Juno pulse | `jobs/pulse.rs` |
| Long-range cannon | `jobs/cannon.rs` |
| anti-nuke | `jobs/antinuke.rs` |
| jammer | `jobs/jammer.rs` |
| radar | `jobs/radar.rs` |
| converter | `jobs/converter.rs` |
| energy | `jobs/energy.rs` |
| builder building (nano turret) | `jobs/nano.rs` |
| lab | `jobs/lab.rs` |

A kind is taken out or added by its line in `JOB_KINDS`. What the kinds share (the builder, the horizon, the hold of
the spots, and what they have found so far: the jobs, the extractor and tower picks, the planned lab's draw and its
rate) lives in `JobCtx`; the pricing after the list stays in `jobs`. A kind returns `Then::NextOption` when the option
is done with, and `Then::NextKind` to let the next kind weigh it too.

## Layer 4: the scheduler (`brain/budget.rs`)

The frame's share of looks, the pick in progress and its cut all live in one `Budget`. A memo's miss charges its look
there, and an estimator never asks for budget. The budget is a guard that will be removed once every decision is
bounded by change (CLAUDE.md §3; [frame-budget.md](frame-budget.md)).

## How a change of structure is checked

`python -I tools/same.py record` keeps what the AI decided on the gate tapes: every order with its content
(`decide --orders`) and the log without its timings. `python -I tools/same.py check` replays the tapes with the code
as it stands and fails at the first order or line that differs. A replay is deterministic (two replays of rs275 on
one code differ only in the lines that hold time), so a difference was made by the change. A restructure is done only
when `check` passes on both tapes to 25:00; a change of behaviour is recorded as a new baseline in the same commit.

## Status

Migration from the one-struct brain (2026-12-03), in this order. Each step passes `same.py check`.

1. Done: the decisions oracle: the order trail (`tape::note_order`), `decide --orders`, `tools/same.py`.
2. Done: facts: `Memo` and `Forget` (with `memo::Gen` for a tuple stamp); the keyed caches moved to it. Single values
   (`enemy_cache`, `force_cache`) and the log dedups (`hold_seen`, `plan_seen`) stay plain fields.
3. Done: scheduler: `Budget` out of `Brain`'s fields; value code reads `budget.cut()`, never `miss_over`.
4. Done: estimators: `est/walk.rs`, `est/raid.rs`, `est/hold.rs` out of `econ.rs` (1,254 lines). The force estimators
   (`enemy_ctx`, `force_value`) stay in `army.rs` with the force types they share.
5. Done: decisions: `jobs` split into its seven kinds in `brain/jobs/` (1,347 lines out of `econ.rs`, now 5,613).
6. Done: clean-up: seven doc comments moved back to their items, three fields set and never read removed (with the
   engine question only one of them used), the wiki's 593 `file:line` references checked by `tools/wiki_refs.py`.
